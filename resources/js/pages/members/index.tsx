import { Avatar } from '@astryxdesign/core/Avatar';
import { Badge } from '@astryxdesign/core/Badge';
import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { List, ListItem } from '@astryxdesign/core/List';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { useForm } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import type { FormEvent } from 'react';

import { errorStatus } from '@/components/form';
import { MemberAvatar } from '@/components/presence';
import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { Channel, Invitation, Member, UnreadCounts, Workspace } from '@/types/models';
import { workspaces } from '@/routes';

const styles = stylex.create({
    noShrink: { flexShrink: 0 },
});

interface Props {
    workspace: Workspace & { members: Member[] };
    channels: Channel[];
    invitations: Invitation[];
    unread: UnreadCounts;
    canAddMembers: boolean;
}

const expiryDate = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' });

const Index = ({ workspace, channels, invitations, canAddMembers, unread }: Props) => {
    return (
        <WorkspaceLayout
            title="Members"
            workspace={workspace}
            channels={channels}
            unread={unread}
            activeMembers
            header={<Heading level={1}>Members</Heading>}
        >
            <VStack gap={4} maxWidth={640}>
                {canAddMembers && <AddMemberForm slug={workspace.slug} />}
                <Card padding={0}>
                    <List>
                        {workspace.members.map((member) => (
                            <ListItem
                                key={member.id}
                                label={member.name}
                                description={member.email}
                                startContent={<MemberAvatar user={member} />}
                                endContent={<Badge label={member.join.role === 'owner' ? 'Owner' : 'Member'} />}
                            />
                        ))}
                    </List>
                </Card>
                {invitations.length > 0 && (
                    <VStack gap={2}>
                        <Heading level={2}>Pending invites</Heading>
                        <Card padding={0}>
                            <List>
                                {invitations.map((invitation) => (
                                    <ListItem
                                        key={invitation.id}
                                        label={invitation.email}
                                        description={`Expires ${expiryDate.format(new Date(invitation.expires_at))}`}
                                        startContent={<Avatar name={invitation.email} size="sm" tooltip={false} />}
                                        endContent={<Badge label="Invited" />}
                                    />
                                ))}
                            </List>
                        </Card>
                    </VStack>
                )}
            </VStack>
        </WorkspaceLayout>
    );
};

const AddMemberForm = ({ slug }: { slug: string }) => {
    const form = useForm({ email: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.submit(workspaces.members.store({ workspace: slug }), { onSuccess: () => form.reset() });
    }

    return (
        <Card>
            <form onSubmit={submit} noValidate>
                <HStack gap={3} align="end">
                    <TextInput
                        label="Add or invite someone by email"
                        type="email"
                        placeholder="teammate@example.com"
                        htmlName="email"
                        width="100%"
                        value={form.data.email}
                        onChange={(value) => form.setData('email', value)}
                        status={errorStatus(form.errors.email)}
                        statusVariant="detached"
                    />
                    <Button
                        type="submit"
                        variant="primary"
                        label="Add member"
                        isLoading={form.processing}
                        xstyle={styles.noShrink}
                    />
                </HStack>
            </form>
        </Card>
    );
};

export default Index;
