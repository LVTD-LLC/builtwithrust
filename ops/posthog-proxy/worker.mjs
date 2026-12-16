// Fixed US upstreams: never accept an upstream URL from a client.
export default {
    async fetch(request) {
        if (!["GET", "HEAD", "OPTIONS", "POST"].includes(request.method)) return new Response(null, {status: 405});
        const url = new URL(request.url);
        const asset = url.pathname.startsWith('/static/') || url.pathname.startsWith('/array/');
        url.hostname = asset ? 'us-assets.i.posthog.com' : 'us.i.posthog.com';
        url.protocol = 'https:';
        url.port = '';
        const headers = new Headers(request.headers);
        headers.delete('cookie');
        headers.delete('authorization');
        headers.delete('host');
        headers.set('X-Forwarded-For', request.headers.get('CF-Connecting-IP') || '');
        const upstream = new Request(url, {
            method: request.method,
            headers,
            body: ['GET', 'HEAD'].includes(request.method) ? null : request.body,
            redirect: 'manual',
            duplex: 'half',
        });
        // No explicit caching: event/flag responses must never be shared.
        return fetch(upstream);
    },
};
