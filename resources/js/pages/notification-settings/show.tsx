import { Card } from '@astryxdesign/core/Card';
import { Switch } from '@astryxdesign/core/Switch';
import { VStack } from '@astryxdesign/core/VStack';
import { router } from '@inertiajs/react';

import { AppLayout } from '@/layouts/app-layout';
import { notificationSettings } from '@/routes';

interface Props {
    mentionEmails: boolean;
    digestEmails: boolean;
}

const Show = ({ mentionEmails, digestEmails }: Props) => {
    function save(changes: Partial<{ mention_emails: boolean; digest_emails: boolean }>) {
        return new Promise<void>((resolve) => {
            router.visit(notificationSettings.update(), {
                data: { mention_emails: mentionEmails, digest_emails: digestEmails, ...changes },
                preserveScroll: true,
                onFinish: () => resolve(),
            });
        });
    }

    return (
        <AppLayout title="Notifications">
            <Card maxWidth={480}>
                <VStack gap={4}>
                    <Switch
                        label="Mention emails"
                        description="Email me when someone @mentions me in a channel."
                        value={mentionEmails}
                        changeAction={(checked) => save({ mention_emails: checked })}
                        labelPosition="start"
                        labelSpacing="spread"
                        width="100%"
                    />
                    <Switch
                        label="Daily digest"
                        description="Email me each morning with the channels that have messages I haven't read."
                        value={digestEmails}
                        changeAction={(checked) => save({ digest_emails: checked })}
                        labelPosition="start"
                        labelSpacing="spread"
                        width="100%"
                    />
                </VStack>
            </Card>
        </AppLayout>
    );
};

export default Show;
