import { site } from '../lib/data'
import { themeCss } from '../lib/theme'
// color comes from catalog
export const GET = () => new Response(themeCss(site.color), { headers: { 'content-type': 'text/css' } })