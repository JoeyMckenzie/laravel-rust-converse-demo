import { Form, Link } from '@inertiajs/react';

import { Field, SubmitButton } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';

const ForgotPassword = () => {
    return (
        <AuthLayout title="Forgot your password?" description="Enter your email and we'll send you a reset link.">
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            autoFocus
                            required
                            error={errors.email}
                        />
                        <SubmitButton disabled={processing}>Email reset link</SubmitButton>
                        <p className="text-center text-sm text-zinc-500">
                            <Link href="/login" className="font-medium text-indigo-600 hover:underline">
                                Back to log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
};

export default ForgotPassword;
