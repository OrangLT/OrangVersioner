import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { defineConfig } from 'astro/config'
import catalog from '../data/catalog.json' with { type: 'json' }
// ci can change address
const url = new URL(process.env.SITE_URL || catalog.site.url)
const theme = readFileSync(new URL('./src/scripts/theme.js', import.meta.url), 'utf8')
// lets inline script run
const themeHash = createHash('sha256').update(theme).digest('base64')

export default defineConfig({
  site: url.origin,
  base: url.pathname,
  // clean urls without slash
  build: { format: 'file' },
  devToolbar: { enabled: false },
  server: { port: 4173 },
  security: {
    csp: {
      directives: ["default-src 'none'", "img-src 'self'", "font-src 'self'", "base-uri 'none'", "form-action 'none'"],
      scriptDirective: { hashes: [`sha256-${themeHash}`] },
    },
  },
  // csp blocks inline fonts
  vite: { build: { assetsInlineLimit: 0 } },
})