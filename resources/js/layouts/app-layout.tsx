import { AppShell } from '@astryxdesign/core/AppShell';
import { Heading } from '@astryxdesign/core/Heading';
import { SideNav, SideNavItem, SideNavSection } from '@astryxdesign/core/SideNav';
import { VStack } from '@astryxdesign/core/VStack';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Brand } from '@/components/brand';
import { FlashBanner } from '@/components/flash-banner';
import { UserFooter } from '@/components/user-footer';
import { dashboard } from '@/routes';

interface Props {
    title: string;
    children: ReactNode;
}

const AppLayout = ({ title, children }: Props) => {
    return (
        <>
            <Head title={title} />
            <AppShell
                contentPadding={8}
                sideNav={
                    <SideNav header={<Brand />} footer={<UserFooter />}>
                        <SideNavSection title="Converse" isHeaderHidden>
                            <SideNavItem label="Workspaces" href={dashboard.show().url} isSelected />
                        </SideNavSection>
                    </SideNav>
                }
            >
                <VStack gap={6} maxWidth={720}>
                    <Heading level={1}>{title}</Heading>
                    <FlashBanner />
                    {children}
                </VStack>
            </AppShell>
        </>
    );
};

export { AppLayout };
