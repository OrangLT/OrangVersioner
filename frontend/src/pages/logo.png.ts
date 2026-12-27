import sharp from 'sharp'
import { logoSvg } from '../lib/logo'
export async function GET() {
  // link previews need png
  const image = await sharp(Buffer.from(logoSvg)).resize(512).png().toBuffer()
  return new Response(new Uint8Array(image), { headers: { 'content-type': 'image/png' } })
}