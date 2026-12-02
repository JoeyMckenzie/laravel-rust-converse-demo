import { Banner } from '@astryxdesign/core/Banner';
import { Card } from '@astryxdesign/core/Card';
import { Heading } from '@astryxdesign/core/Heading';
import { Link } from '@astryxdesign/core/Link';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { Head, usePage } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import type { ReactNode } from 'react';

import { Brand } from '@/components/brand';

import { welcome } from '@/routes';

interface Props {
    title: string;
    description: string;
    children: ReactNode;
}

const styles = stylex.create({
    page: {
        alignItems: 'center',
        backgroundColor: colorVars['--color-background-body'],
        display: 'flex',
        flexDirection: 'column',
        gap: spacingVars['--spacing-6'],
        justifyContent: 'center',
        minHeight: '100dvh',
        padding: spacingVars['--spacing-6'],
    },
});

const AuthLayout = ({ title, description, children }: Props) => {
    const { status } = usePage().props;

    return (
        <>
            <Head title={title} />
            <div {...stylex.props(styles.page)}>
                <Link href={welcome.show().url} color="inherit">
                    <Brand />
                </Link>
                <Card width={400} maxWidth="100%" padding={8} elevation="low">
                    <VStack gap={6}>
                        <VStack gap={1}>
                            <Heading level={1}>{title}</Heading>
                            <Text color="secondary">{description}</Text>
                        </VStack>
                        {status && <Banner status="success" title={status} />}
                        {children}
                    </VStack>
                </Card>
            </div>
        </>
    );
};

export { AuthLayout };
