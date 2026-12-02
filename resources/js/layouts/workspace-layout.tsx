import { AppShell } from '@astryxdesign/core/AppShell';
import { Badge } from '@astryxdesign/core/Badge';
import { Button } from '@astryxdesign/core/Button';
import { Icon } from '@astryxdesign/core/Icon';
import { IconButton } from '@astryxdesign/core/IconButton';
import { SideNav, SideNavHeading, SideNavItem, SideNavSection } from '@astryxdesign/core/SideNav';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { Head, useForm } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import { useState, type FormEvent, type ReactNode, type SVGProps } from 'react';

import { errorStatus } from '@/components/form';
import { FlashBanner } from '@/components/flash-banner';
import { ConnectionBanner, WorkspacePresence } from '@/components/presence';
import { SearchPalette } from '@/components/search-palette';
import { UserFooter } from '@/components/user-footer';
import type { Channel, UnreadCounts, Workspace } from '@/types/models';
import { dashboard, workspaces } from '@/routes';

interface Props {
    title: string;
    workspace: Workspace;
    channels: Channel[];
    unread: UnreadCounts;
    activeChannelId?: number;
    activeMembers?: boolean;
    /** Size the body to the viewport so a child such as ChatLayout scrolls itself. */
    fill?: boolean;
    header: ReactNode;
    children: ReactNode;
}

const styles = stylex.create({
    page: {
        display: 'flex',
        flexDirection: 'column',
        height: '100%',
    },
    header: {
        borderBottomColor: colorVars['--color-border'],
        borderBottomStyle: 'solid',
        borderBottomWidth: 1,
        paddingBlock: spacingVars['--spacing-3'],
        paddingInline: spacingVars['--spacing-6'],
    },
    body: {
        flexGrow: 1,
        padding: spacingVars['--spacing-6'],
    },
    fill: {
        minHeight: 0,
        paddingBlock: 0,
    },
    addChannel: {
        paddingInline: spacingVars['--spacing-2'],
        paddingBlockEnd: spacingVars['--spacing-2'],
    },
});

const WorkspaceLayout = (props: Props) => {
    const {
        title,
        workspace,
        channels,
        unread,
        activeChannelId,
        activeMembers = false,
        fill = false,
        header,
        children,
    } = props;
    const params = { workspace: workspace.slug };
    const [addingChannel, setAddingChannel] = useState(false);

    return (
        <WorkspacePresence workspace={workspace.slug}>
            <Head title={`${title} · ${workspace.name}`} />
            <AppShell
                sideNav={
                    <SideNav
                        header={<SideNavHeading heading={workspace.name} />}
                        footer={<UserFooter />}
                        topContent={
                            <VStack gap={1}>
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    label="Switch workspace"
                                    href={dashboard.show().url}
                                />
                                <SearchPalette workspace={workspace} channels={channels} />
                            </VStack>
                        }
                    >
                        <SideNavSection
                            title="Channels"
                            endContent={
                                <IconButton
                                    icon={<Icon icon={PlusIcon} />}
                                    label="Add a channel"
                                    variant="ghost"
                                    size="sm"
                                    onClick={() => setAddingChannel((adding) => !adding)}
                                />
                            }
                        >
                            {addingChannel && (
                                <NewChannelForm workspace={workspace.slug} onCreated={() => setAddingChannel(false)} />
                            )}
                            {channels.map((channel) => (
                                <SideNavItem
                                    key={channel.id}
                                    label={`# ${channel.name}`}
                                    href={workspaces.channels.show({ ...params, channel: channel.id }).url}
                                    isSelected={channel.id === activeChannelId}
                                    endContent={
                                        unread[channel.id] ? (
                                            <Badge label={unread[channel.id]} variant="info" />
                                        ) : undefined
                                    }
                                />
                            ))}
                        </SideNavSection>
                        <SideNavSection title="Workspace">
                            <SideNavItem
                                label="Members"
                                href={workspaces.members.index(params).url}
                                isSelected={activeMembers}
                            />
                        </SideNavSection>
                    </SideNav>
                }
            >
                <div {...stylex.props(fill && styles.page)}>
                    <header {...stylex.props(styles.header)}>{header}</header>
                    <VStack gap={4} xstyle={[styles.body, fill && styles.fill]}>
                        <ConnectionBanner />
                        <FlashBanner />
                        {children}
                    </VStack>
                </div>
            </AppShell>
        </WorkspacePresence>
    );
};

const NewChannelForm = ({ workspace, onCreated }: { workspace: string; onCreated: () => void }) => {
    const form = useForm({ name: '', topic: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.submit(workspaces.channels.store({ workspace }), { onSuccess: onCreated });
    }

    return (
        <form onSubmit={submit} noValidate {...stylex.props(styles.addChannel)}>
            <VStack gap={2}>
                <TextInput
                    label="Channel name"
                    size="sm"
                    placeholder="new-channel"
                    htmlName="name"
                    hasAutoFocus
                    value={form.data.name}
                    onChange={(value) => form.setData('name', value)}
                    status={errorStatus(form.errors.name)}
                    statusVariant="detached"
                />
                <TextInput
                    label="Topic"
                    size="sm"
                    isOptional
                    htmlName="topic"
                    value={form.data.topic}
                    onChange={(value) => form.setData('topic', value)}
                    status={errorStatus(form.errors.topic)}
                />
                <Button type="submit" variant="primary" size="sm" label="Create channel" isLoading={form.processing} />
            </VStack>
        </form>
    );
};

const PlusIcon = (props: SVGProps<SVGSVGElement>) => {
    return (
        <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth={1.75} strokeLinecap="round" {...props}>
            <path d="M10 4v12M4 10h12" />
        </svg>
    );
};

export { WorkspaceLayout };
