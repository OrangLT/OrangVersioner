use std::fmt::Write;

use crate::model::{RankedPackage, Status};

const UNITS_PER_EM: u32 = 2048;
// letter widths, DejaVu Sans
const ADVANCES: [u32; 95] = [651, 821, 942, 1716, 1303, 1946, 1597, 563, 799, 799, 1024, 1716, 651, 739, 651, 690, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 1303, 690, 690, 1716, 1716, 1716, 1087, 2048, 1401, 1405, 1430, 1577, 1294, 1178, 1587, 1540, 604, 604, 1343, 1141, 1767, 1532, 1612, 1235, 1612, 1423, 1300, 1251, 1499, 1401, 2025, 1403, 1251, 1403, 799, 690, 799, 1716, 1024, 1024, 1255, 1300, 1126, 1300, 1260, 721, 1300, 1298, 569, 569, 1186, 569, 1995, 1298, 1253, 1300, 1300, 842, 1067, 803, 1298, 1212, 1675, 1212, 1212, 1075, 1303, 690, 1303, 1716,];
const FONT: &str = "DejaVu Sans,Verdana,Geneva,sans-serif";
const FONT_SIZE: u32 = 11;
const PADDING: u32 = 10;
const ROW_HEIGHT: usize = 20;
const HEADER_HEIGHT: usize = 25;
const HEADER_WIDTH: usize = 155;
const MINIMUM_VALUE_WIDTH: usize = 60;
const MAXIMUM_VERSION_LENGTH: usize = 13;
const BLUE: &str = "#007ec6";

// green, red, grey
fn color(status: Status) -> &'static str {
    match status {
        Status::Newest | Status::Unique | Status::Devel => "#4c1",
        Status::Outdated | Status::Legacy => "#e05d44",
        Status::Rolling => "#9f9f9f",
    }
}

// text width without browser
fn cell_width(text: &str) -> usize {
    let units: u32 = text
        .chars()
        .map(|character| {
            (character as usize)
                .checked_sub(32)
                .and_then(|index| ADVANCES.get(index))
                .copied()
                .unwrap_or(UNITS_PER_EM)
        })
        .sum();
    (units * FONT_SIZE / UNITS_PER_EM + PADDING) as usize
}

// safe inside svg
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// cut long versions
fn shorten(version: &str) -> String {
    if version.chars().count() <= MAXIMUM_VERSION_LENGTH {
        return version.to_string();
    }
    let start: String = version.chars().take(MAXIMUM_VERSION_LENGTH - 1).collect();
    format!(
        "{}…",
        start.trim_end_matches(|character: char| !character.is_alphanumeric())
    )
}

// one text with shadow
fn label(svg: &mut String, text: &str, x: usize, y: usize, anchor: &str) {
    let text = escape(text);
    // fake text shadow
    let shadow = y + 1;
    let _ = write!(
        svg,
        r##"<text x="{x}" y="{shadow}" text-anchor="{anchor}" dominant-baseline="central" fill="#010101" fill-opacity=".3">{text}</text><text x="{x}" y="{y}" text-anchor="{anchor}" dominant-baseline="central">{text}</text>"##
    );
}

// rounded svg box
fn frame(width: usize, height: usize, title: &str, body: &str) -> String {
    let title = escape(title);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" role="img" aria-label="{title}"><title>{title}</title><clipPath id="clip"><rect rx="3" width="100%" height="100%"/></clipPath><linearGradient id="grad" x2="0" y2="100%"><stop offset="0" stop-color="#bbb" stop-opacity=".1"/><stop offset="1" stop-opacity=".1"/></linearGradient><g clip-path="url(#clip)"><rect width="100%" height="100%" fill="#555"/>{body}</g></svg>"##
    )
}

struct Column<'a> { cells: Vec<(&'a str, String, &'static str)>, name_width: usize, value_width: usize, }

// big badge with table
pub fn vertical(repositories: &[RankedPackage], columns: usize) -> String {
    // rows in each colum
    let rows = repositories.len().div_ceil(columns);
    let mut layout: Vec<Column> = repositories
        .chunks(rows.max(1))
        .map(|chunk| {
            let cells: Vec<_> = chunk
                .iter()
                .map(|ranked| {
                    let package = &ranked.package;
                    (
                        package.repo_name.as_str(),
                        shorten(&package.version),
                        color(ranked.status),
                    )
                })
                .collect();
            let names = cells.iter().map(|(name, _, _)| cell_width(name));
            let values = cells.iter().map(|(_, version, _)| cell_width(version));
            Column {
                name_width: names.max().unwrap_or(0),
                value_width: values.max().unwrap_or(0).max(MINIMUM_VALUE_WIDTH),
                cells,
            }
        })
        .collect();

    let natural: usize = layout
        .iter()
        .map(|column| column.name_width + column.value_width)
        .sum();
    let width = natural.max(HEADER_WIDTH);
    if let Some(first) = layout.first_mut() {
        // stretch to fit heading
        first.name_width += width - natural;
    }

    let heading = if repositories.is_empty() {"No known packages"} else {"Packaging status"};
    let mut body = format!(r##"<g fill="#fff" font-family="{FONT}" font-size="15" font-weight="bold">"##);
    label(&mut body, heading, width / 2, 12, "middle");
    body.push_str("</g>");
    let mut texts = String::new();
    // x position of column
    let mut left = 0;
    for column in &layout {
        let middle = left + column.name_width;
        let value_width = column.value_width;
        for (index, (name, version, fill)) in column.cells.iter().enumerate() {
            let y = HEADER_HEIGHT + index * ROW_HEIGHT;
            let _ = write!(
                body,
                r#"<rect x="{middle}" y="{y}" width="{value_width}" height="{ROW_HEIGHT}" fill="{fill}"/>"#
            );
            label(&mut texts, name, middle - 5, y + ROW_HEIGHT / 2, "end");
            label(
                &mut texts,
                version,
                middle + value_width / 2,
                y + ROW_HEIGHT / 2,
                "middle",
            );
        }
        left = middle + value_width;
    }

    for row in 0..rows {
        let y = HEADER_HEIGHT + row * ROW_HEIGHT;
        let _ = write!(
            body,
            r#"<rect y="{y}" width="100%" height="{ROW_HEIGHT}" fill="url(#grad)"/>"#
        );
    }
    let _ = write!(
        body,
        r##"<g fill="#fff" font-family="{FONT}" font-size="{FONT_SIZE}">{texts}</g>"##
    );
    frame(width, HEADER_HEIGHT + rows * ROW_HEIGHT, heading, &body)
}

// smol two part badge
fn tiny(name: &str, value: &str, fill: &str) -> String {
    let name_width = cell_width(name);
    let value_width = cell_width(value);
    let mut body = format!(
        r##"<rect x="{name_width}" width="{value_width}" height="100%" fill="{fill}"/><rect width="100%" height="100%" fill="url(#grad)"/><g fill="#fff" font-family="{FONT}" font-size="{FONT_SIZE}">"##
    );
    label(&mut body, name, name_width - 5, ROW_HEIGHT / 2, "end");
    label(
        &mut body,
        value,
        name_width + value_width / 2,
        ROW_HEIGHT / 2,
        "middle",
    );
    body.push_str("</g>");
    frame(
        name_width + value_width,
        ROW_HEIGHT,
        &format!("{name}: {value}"),
        &body,
    )
}

pub fn repository_count(repositories: &[RankedPackage]) -> String {tiny("in repositories", &repositories.len().to_string(), BLUE)}

pub fn latest_version(newest: Option<&str>) -> String {
    tiny(
        "latest packaged version",
        &shorten(newest.unwrap_or("-")),
        BLUE,
    )
}

pub fn repository(ranked: &RankedPackage) -> String {
    let package = &ranked.package;
    tiny(
        &format!("{} package", package.repo_name),
        &shorten(&package.version),
        color(ranked.status),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Package;
    fn ranked(repo_name: &str, version: &str, status: Status) -> RankedPackage {
        RankedPackage {
            package: Package {
                repo_name: repo_name.into(),
                version: version.into(),
                ..Package::default()
            },
            status,
        }
    }

    fn has_size(svg: &str, width: usize, height: usize) -> bool {svg.contains(&format!(r#"svg" width="{width}" height="{height}""#))}

    #[test]
    fn two_short_rows_use_the_minimum_width() {
        let badge = vertical(
            &[
                ranked("AUR", "10.1.0", Status::Newest),
                ranked("VAUR", "10.1.0", Status::Newest),
            ],
            1,
        );
        assert!(has_size(&badge, 155, 65));
    }

    #[test]
    fn columns_split_the_rows() {
        let packages = ["A", "B", "C", "D", "E"].map(|name| ranked(name, "1.0", Status::Newest));
        assert!(vertical(&packages, 1).contains(r#"height="125""#));
        assert!(vertical(&packages, 2).contains(r#"height="85""#));
        assert!(vertical(&packages, 3).contains(r#"height="65""#));
    }

    #[test]
    fn a_project_without_packages_still_has_a_badge() {
        let badge = vertical(&[], 1);
        assert!(badge.contains("No known packages"));
        assert!(has_size(&badge, 155, 25));
    }

    #[test]
    fn outdated_packages_are_red() {
        assert!(repository(&ranked("AUR", "1.0", Status::Outdated)).contains("#e05d44"));
    }

    #[test]
    fn long_versions_are_shortened() {
        assert_eq!(shorten("11.0.0.pre2.r2.g194b72f18"), "11.0.0.pre2…");
        assert_eq!(shorten("10.1.0"), "10.1.0");
    }

    #[test]
    fn names_are_escaped() {
        let badge = vertical(&[ranked("<script>", "1\"&", Status::Newest)], 1);
        assert!(!badge.contains("<script>"));
        assert!(badge.contains("1&quot;&amp;"));
    }
}