type Rgb = [number, number, number]
const white: Rgb = [255, 255, 255]
const black: Rgb = [0, 0, 0]
function parse(color: string): Rgb {
  if (!/^#[0-9a-f]{6}$/i.test(color)) throw new Error(`${color} is not a color like #1d6ff2`)
  return [1, 3, 5].map((start) => parseInt(color.slice(start, start + 2), 16)) as Rgb
}
const format = (color: Rgb) => `#${color.map((part) => Math.round(part).toString(16).padStart(2, '0')).join('')}`

// amount 1 keeps color
const mix = (color: Rgb, other: Rgb, amount: number) =>
  color.map((part, index) => part * amount + other[index]! * (1 - amount)) as Rgb

// wcag brightness formula
function luminance(color: Rgb): number {
  const [red, green, blue] = color.map((part) => {
    const value = part / 255
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  }) as Rgb
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue
}

// 1 bad, 21 best
export function contrast(a: string, b: string): number {
  const [low, high] = [luminance(parse(a)), luminance(parse(b))].sort((x, y) => x - y) as [number, number]
  return (high + 0.05) / (low + 0.05)
}

// mix until readable
function readable(color: Rgb, page: Rgb, towards: Rgb, ratio: number): string {
  for (let amount = 1; amount > 0; amount -= 0.05) {
    const candidate = format(mix(color, towards, amount))
    if (contrast(candidate, format(page)) >= ratio) return candidate
  }
  return format(towards)
}

// all colors from one
export function palette(color: string) {
  const brand = parse(color)
  // grey with brand tint
  const grey = (level: number) => mix(brand, [level, level, level], 0.14)
  // one set per theme
  const shades = (page: Rgb, ink: Rgb, soft: number, faint: number) => {
    const tint = (amount: number) => format(mix(brand, page, amount))
    const raised = mix(brand, page, 0.05)
    return {
      page: format(page),
      raised: format(raised),
      sunken: tint(0.08),
      line: tint(0.16),
      'line-strong': tint(0.32),
      text: format(mix(brand, ink, 0.08)),
      soft: readable(grey(soft), raised, ink, 7),
      faint: readable(grey(faint), raised, ink, 4.6),
      accent: readable(brand, raised, ink, 4.6),
    }
  }
  return {
    brand: format(brand),
    lift: format(mix(brand, white, 0.82)),
    // white or black text
    onBrand: contrast(format(brand), '#ffffff') >= 4.5 ? '#ffffff' : '#000000',
    light: shades(white, black, 75, 105),
    dark: shades(black, white, 190, 145),
  }
}

// becomes theme.css
export function themeCss(color: string): string {
  const { brand, lift, onBrand, light, dark } = palette(color)
  const pairs = Object.entries(light).map(
    ([name, value]) => `  --${name}: light-dark(${value}, ${dark[name as keyof typeof dark]});`,
  )
  return [':root {', `  --brand: ${brand};`, `  --lift: ${lift};`, `  --on-brand: ${onBrand};`, ...pairs, '}'].join('\n')
}