import type { NextConfig } from 'next';

const apiUrl = process.env.API_URL ?? 'http://localhost:4000';

const nextConfig: NextConfig = {
  reactStrictMode: true,
  // The Docker image runs Next.js's self-contained server (infra/docker).
  output: process.env.NEXT_OUTPUT === 'standalone' ? 'standalone' : undefined,
  poweredByHeader: false,
  experimental: {
    // The relay keeps a request's body up to this size, and silently cuts
    // what is beyond: a margin above the 10 MiB a deposited document may
    // weigh (ADR-095, ADR-097), so that no file the API takes is cut.
    proxyClientMaxBodySize: '11mb',
    // How long the relay waits on the API without a byte, 30 s by default:
    // the time a deposited file's reading may take (`EXTRACTION_TIMEOUT`),
    // so a margin above it, for the API's own answer to come back.
    proxyTimeout: 60_000,
  },
  // The browser only talks to this origin; /api/* is relayed to the API so
  // that session cookies stay first-party and no CORS is needed.
  // Former addresses of the screens the menu gathered (ADR-229): links in
  // e-mails already sent, bookmarks and history keep reaching them.
  async redirects() {
    return [
      { source: '/operations', destination: '/history', permanent: false },
      { source: '/operations/:id', destination: '/history/:id', permanent: false },
      { source: '/missions', destination: '/automations/missions', permanent: false },
      {
        source: '/scheduled-tasks',
        destination: '/automations/scheduled-tasks',
        permanent: false,
      },
      { source: '/inbound-hooks', destination: '/automations/triggers', permanent: false },
    ];
  },
  async rewrites() {
    return [{ source: '/api/:path*', destination: `${apiUrl}/:path*` }];
  },
  async headers() {
    return [
      {
        source: '/:path*',
        headers: [
          { key: 'X-Content-Type-Options', value: 'nosniff' },
          { key: 'Referrer-Policy', value: 'strict-origin-when-cross-origin' },
          { key: 'X-Frame-Options', value: 'DENY' },
          { key: 'Permissions-Policy', value: 'camera=(), microphone=(), geolocation=()' },
          { key: 'Cross-Origin-Opener-Policy', value: 'same-origin' },
        ],
      },
    ];
  },
};

export default nextConfig;
