import { Button } from '@astryxdesign/core/Button';
import { VStack } from '@astryxdesign/core/VStack';
import type { FormEvent, ReactNode } from 'react';

/** Maps an Inertia validation error onto Astryx's field status prop. */
const errorStatus = (error: string | undefined) => {
    return error ? { type: 'error' as const, message: error } : undefined;
};

interface AuthFormProps {
    submitLabel: string;
    processing: boolean;
    onSubmit: () => void;
    children: ReactNode;
    footer?: ReactNode;
}

const AuthForm = ({ submitLabel, processing, onSubmit, children, footer }: AuthFormProps) => {
    function submit(event: FormEvent) {
        event.preventDefault();
        onSubmit();
    }

    return (
        <form onSubmit={submit} noValidate>
            <VStack gap={4}>
                {children}
                <Button type="submit" variant="primary" label={submitLabel} isLoading={processing} width="100%" />
                {footer}
            </VStack>
        </form>
    );
};

export { errorStatus, AuthForm };
