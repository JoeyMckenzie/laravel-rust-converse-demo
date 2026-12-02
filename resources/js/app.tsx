import '../css/app.css';
import { Theme } from '@astryxdesign/core/theme';
import { LinkProvider } from '@astryxdesign/core/Link';
import { createInertiaApp, Link, router } from '@inertiajs/react';

import { defaultThemeSlug, themes } from '../../astryx-themes';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#4f46e5',
    },
    withApp: (app) => (
        <Theme theme={themes[defaultThemeSlug]}>
            <LinkProvider component={Link}>{app}</LinkProvider>
        </Theme>
    ),
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
