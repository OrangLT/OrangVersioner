const key = 'color-scheme'
const system = matchMedia('(prefers-color-scheme: dark)')
const meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]')!
// one timer per button
const timers = new WeakMap<Element, number>()
function store(value: string | null) {
  try {
    if (value) localStorage.setItem(key, value)
    else localStorage.removeItem(key)
  // storage can be blocked
  } catch {
    return
  }
}

function isDark() {return meta.content === 'light dark' ? system.matches : meta.content === 'dark'}

function toggleTheme() {
  const dark = !isDark()
  // null follows system
  const override = dark === system.matches ? null : dark ? 'dark' : 'light'
  store(override)
  meta.content = override ?? 'light dark'
}

async function copy(button: HTMLElement) {
  const status = button.parentElement?.querySelector('.copy-status')
  const code = document.getElementById(button.dataset['copy'] ?? '')
  if (!status || !code) return
  try {
    await navigator.clipboard.writeText(code.textContent ?? '')
    status.textContent = 'Copied'
  } catch {
    status.textContent = 'Copy failed'
  }
  clearTimeout(timers.get(button))
  timers.set(button, window.setTimeout(() => (status.textContent = ''), 2000))
}

// one listener for everything
document.addEventListener('click', (event) => {
  if (!(event.target instanceof Element)) return
  if (event.target.closest('[data-theme-toggle]')) toggleTheme()
  const button = event.target.closest<HTMLElement>('[data-copy]')
  if (button) void copy(button)
})

// other tabs change too
addEventListener('storage', (event) => {
  // null means storage cleared
  if (event.key === key || event.key === null) meta.content = ['light', 'dark'].includes(event.newValue ?? '') ? event.newValue! : 'light dark'
})