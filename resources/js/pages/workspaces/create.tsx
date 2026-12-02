import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { HStack } from '@astryxdesign/core/HStack';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { errorStatus } from '@/components/form';
import { AppLayout } from '@/layouts/app-layout';
import type { NewWorkspace } from '@/types/generated';
import { dashboard, workspaces } from '@/routes';

const Create = () => {
    const form = useForm<NewWorkspace>({ name: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.submit(workspaces.store());
    }

    return (
        <AppLayout title="Create a workspace">
            <Card maxWidth={480}>
                <form onSubmit={submit} noValidate>
                    <VStack gap={4}>
                        <TextInput
                            label="Workspace name"
                            description="We'll create a #general channel and make you the owner."
                            placeholder="Acme Inc."
                            htmlName="name"
                            hasAutoFocus
                            value={form.data.name}
                            onChange={(value) => form.setData('name', value)}
                            status={errorStatus(form.errors.name)}
                        />
                        <HStack gap={2}>
                            <Button
                                type="submit"
                                variant="primary"
                                label="Create workspace"
                                isLoading={form.processing}
                            />
                            <Button variant="ghost" label="Cancel" href={dashboard.show().url} />
                        </HStack>
                    </VStack>
                </form>
            </Card>
        </AppLayout>
    );
};

export default Create;
