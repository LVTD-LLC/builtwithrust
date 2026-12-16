import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from './worker.mjs';

test('routes SDK and remote config to assets, ingestion and flags to API', async () => {
    const original = globalThis.fetch;
    try {
        for (const [path, host] of [['/static/array.js', 'us-assets.i.posthog.com'], ['/array/phc_test/config', 'us-assets.i.posthog.com'], ['/e/?v=1', 'us.i.posthog.com'], ['/flags/?v=2', 'us.i.posthog.com']]) {
            globalThis.fetch = async (req) => {
                assert.equal(req.url, `https://${host}${path}`);
                assert.equal(req.headers.get('cookie'), null);
                assert.equal(req.headers.get('authorization'), null);
                assert.equal(req.headers.get('x-forwarded-for'), '203.0.113.2');
                assert.equal(req.redirect, 'manual');
                return new Response('upstream', { status: 202 });
            };
            const response = await worker.fetch(new Request(`https://e.builtwithrust.com${path}`, { headers: { cookie: 'private', authorization: 'Bearer private', 'CF-Connecting-IP': '203.0.113.2', 'X-Forwarded-For': 'spoofed' } }));
            assert.equal(response.status, 202);
        }
    } finally { globalThis.fetch = original; }
});

test('preserves POST bytes, content type, origin, and upstream errors', async () => {
    const original = globalThis.fetch;
    try {
        globalThis.fetch = async (req) => {
            assert.equal(req.method, 'POST');
            assert.equal(await req.text(), '{"event":"test"}');
            assert.equal(req.headers.get('content-type'), 'application/json');
            assert.equal(req.headers.get('origin'), 'https://builtwithrust.com');
            return new Response('retry', { status: 429 });
        };
        const response = await worker.fetch(new Request('https://e.builtwithrust.com/e/', { method: 'POST', headers: { 'Content-Type': 'application/json', Origin: 'https://builtwithrust.com' }, body: '{"event":"test"}' }));
        assert.equal(response.status, 429);
    } finally { globalThis.fetch = original; }
});
