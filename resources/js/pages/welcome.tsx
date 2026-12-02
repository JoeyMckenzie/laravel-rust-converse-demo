import { Button } from '@astryxdesign/core/Button';
import { HStack } from '@astryxdesign/core/HStack';
import { Link } from '@astryxdesign/core/Link';
import { colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { usePage } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useEffect, useRef, useState } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

import type { WelcomeProps } from '@/types/generated';
import { dashboard, registrations, sessions } from '@/routes';

const docs = 'https://laravel.com/rust/docs';

const styles = stylex.create({
    page: {
        backgroundColor: colorVars['--color-background-body'],
        minHeight: '100dvh',
        overflow: 'hidden',
        position: 'relative',
    },
    nav: {
        insetInlineEnd: spacingVars['--spacing-6'],
        position: 'absolute',
        top: spacingVars['--spacing-6'],
    },
    footer: {
        bottom: spacingVars['--spacing-6'],
        insetInline: 0,
        position: 'absolute',
    },
    logo: {
        height: 24,
        opacity: 0.65,
        width: 'auto',
    },
    sky: {
        backgroundPosition: 'top',
        backgroundRepeat: 'no-repeat',
        backgroundSize: 'cover',
        inset: 0,
        opacity: 0.2,
        position: 'absolute',
    },
    skyImage: (url: string) => ({
        backgroundImage: `url(${url})`,
    }),
    canvas: {
        height: '100%',
        inset: 0,
        pointerEvents: 'none',
        position: 'absolute',
        width: '100%',
    },
});

const Welcome = ({ laravelVersion }: WelcomeProps) => {
    const { auth } = usePage().props;

    return (
        <div {...stylex.props(styles.page)}>
            <Terrain />

            <HStack gap={2} xstyle={styles.nav}>
                {auth.user ? (
                    <Button variant="primary" label="Dashboard" href={dashboard.show().url} />
                ) : (
                    <>
                        <Button variant="ghost" label="Log in" href={sessions.create().url} />
                        <Button variant="primary" label="Register" href={registrations.create().url} />
                    </>
                )}
            </HStack>

            <HStack gap={4} justify="center" align="center" xstyle={styles.footer}>
                <img
                    src={laravel}
                    alt="Laravel"
                    title={`Laravel for Rust v${laravelVersion}`}
                    {...stylex.props(styles.logo)}
                />
                <Link href={docs} isExternalLink size="xsm" color="secondary">
                    Documentation
                </Link>
            </HStack>
        </div>
    );
};

/** Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. */
const Terrain = () => {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas.current!))
            .then((dispose) => {
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && <div {...stylex.props(styles.sky, styles.skyImage(sky))} />}
            <canvas ref={canvas} aria-hidden {...stylex.props(styles.canvas)} />
        </>
    );
};

export default Welcome;
