import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { VStack } from '@astryxdesign/core/VStack';
import { router, useForm, usePage } from '@inertiajs/react';

import { AuthLayout } from '@/layouts/auth-layout';
import type { Invitation, User, Workspace } from '@/types/models';
import { dashboard, sessions } from '@/routes';

interface Props {
    invitation: Invitation & { workspace: Workspace; inviter: User };
    expired: boolean;
    canAccept: boolean;
    acceptUrl: string;
}

const Show = ({ invitation, expired, canAccept, acceptUrl }: Props) => {
    const { auth } = usePage().props;
    const form = useForm({});
    const { workspace, inviter } = invitation;

    if (expired) {
        return (
            <AuthLayout
                title="This invite has expired"
                description={`Ask ${inviter.name} to invite you to ${workspace.name} again.`}
            >
                <Button
                    variant="secondary"
                    label="Go to your dashboard"
                    width="100%"
                    onClick={() => router.visit(dashboard.show())}
                />
            </AuthLayout>
        );
    }

    return (
        <AuthLayout
            title={`Join ${workspace.name}`}
            description={`${inviter.name} invited ${invitation.email} to ${workspace.name} on Converse.`}
        >
            {canAccept ? (
                <Button
                    variant="primary"
                    label={`Join ${workspace.name}`}
                    width="100%"
                    isLoading={form.processing}
                    onClick={() => form.post(acceptUrl)}
                />
            ) : (
                <VStack gap={4}>
                    <Banner
                        status="warning"
                        title={`You're logged in as ${auth.user?.email}`}
                        description={`Log in as ${invitation.email} to accept this invite.`}
                    />
                    <Button
                        variant="secondary"
                        label="Log out"
                        width="100%"
                        onClick={() => router.visit(sessions.destroy())}
                    />
                </VStack>
            )}
        </AuthLayout>
    );
};

export default Show;
