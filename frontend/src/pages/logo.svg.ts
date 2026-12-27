import { logoSvg } from '../lib/logo'
export const GET = () => new Response(logoSvg, { headers: { 'content-type': 'image/svg+xml' } })