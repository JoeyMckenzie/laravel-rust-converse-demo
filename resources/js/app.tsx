import '../css/app.css';
import { Theme } from '@astryxdesign/core/theme';
import { LinkProvider } from '@astryxdesign/core/Link';
import { createInertiaApp, Link, router, socketId } from '@inertiajs/react';
import { echo as liveEcho } from '@inertiajs/react/echo';
import { configureEcho, echo } from '@laravel/echo-react';

import type { SharedReverb } from '@/types/global';
import { defaultThemeSlug, themes } from '../../astryx-themes';

// The server shares where browsers reach Reverb, so the address isn't baked in at build time. Without
// Reverb, Echo's null broadcaster keeps every realtime hook a quiet no-op...
const connectEcho = (reverb: SharedReverb | null) => {
    if (!reverb) {
        configureEcho({ broadcaster: 'null' });
        return;
    }

    configureEcho({
        broadcaster: 'reverb',
        namespace: false,
        key: reverb.key,
        wsHost: reverb.host,
        wsPort: reverb.port,
        wssPort: reverb.port,
        forceTLS: reverb.scheme === 'https',
        enabledTransports: ['ws', 'wss'],
    });
    socketId.resolveUsing(() => echo().socketId());
};

void createInertiaApp({
    serverHead: true,
    live: liveEcho(),
    progress: {
        color: '#4f46e5',
    },
    withApp: (app, { page }) => {
        connectEcho(page.props.reverb);

        return (
            <Theme theme={themes[defaultThemeSlug]}>
                <LinkProvider component={Link}>{app}</LinkProvider>
            </Theme>
        );
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
