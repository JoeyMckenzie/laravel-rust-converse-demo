import { Avatar } from '@astryxdesign/core/Avatar';
import { Button } from '@astryxdesign/core/Button';
import { HStack } from '@astryxdesign/core/HStack';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { router, usePage } from '@inertiajs/react';

import { sessions } from '@/routes';

const UserFooter = () => {
    const { user } = usePage().props.auth;

    if (!user) {
        return null;
    }

    return (
        <HStack gap={2} align="center" padding={2}>
            <Avatar name={user.name} size="sm" tooltip={false} />
            <VStack gap={0}>
                <Text weight="medium" maxLines={1}>
                    {user.name}
                </Text>
                <Text size="sm" color="secondary" maxLines={1}>
                    {user.email}
                </Text>
            </VStack>
            <Button label="Log out" variant="ghost" size="sm" onClick={() => router.visit(sessions.destroy())} />
        </HStack>
    );
};

export { UserFooter };
