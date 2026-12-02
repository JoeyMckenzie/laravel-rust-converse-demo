import { Button } from '@astryxdesign/core/Button';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { router, useForm } from '@inertiajs/react';

import { AuthLayout } from '@/layouts/auth-layout';

import type { VerifyEmailProps } from '@/types/generated';
import { emailVerification, sessions } from '@/routes';

const VerifyEmail = ({ email }: VerifyEmailProps) => {
    const form = useForm({});

    return (
        <AuthLayout title="Verify your email" description={`We sent a verification link to ${email}.`}>
            <VStack gap={4}>
                <Text color="secondary" as="p">
                    Open the link in that email to finish setting up your account. Didn't get it?
                </Text>
                <Button
                    variant="primary"
                    label="Resend verification email"
                    width="100%"
                    isLoading={form.processing}
                    onClick={() => form.submit(emailVerification.store())}
                />
                <Button variant="ghost" label="Log out" width="100%" onClick={() => router.visit(sessions.destroy())} />
            </VStack>
        </AuthLayout>
    );
};

export default VerifyEmail;
