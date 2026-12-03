import type { APIRoute } from 'astro'

export const GET: APIRoute = () => {
  const base = import.meta.env.BASE_URL.replace(/\/$/, '')
  const manifest = {
    name: 'VBAN Desktop',
    short_name: 'VBAN Desktop',
    start_url: `${base}/`,
    display: 'standalone',
    background_color: '#0C0E12',
    theme_color: '#F5A623',
    icons: [
      {
        src: `${base}/favicon.svg`,
        sizes: 'any',
        type: 'image/svg+xml',
      },
    ],
  }
  return new Response(JSON.stringify(manifest, null, 2), {
    headers: { 'Content-Type': 'application/manifest+json; charset=utf-8' },
  })
}
