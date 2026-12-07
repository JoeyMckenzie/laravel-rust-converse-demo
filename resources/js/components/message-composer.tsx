import { ChatComposer, ChatComposerDrawer } from '@astryxdesign/core/Chat';
import { HStack } from '@astryxdesign/core/HStack';
import { Icon } from '@astryxdesign/core/Icon';
import { IconButton } from '@astryxdesign/core/IconButton';
import { Text } from '@astryxdesign/core/Text';
import type { UrlMethodPair } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { useRef, useState, type ReactNode } from 'react';

interface Props {
    action: UrlMethodPair;
    channelName: string;
    /** Called as the user types, such as to tell others they are typing. */
    onType?: () => void;
    /** What others are doing in the channel, shown above the input. */
    activity?: ReactNode;
}

const MessageComposer = ({ action, channelName, onType, activity }: Props) => {
    const [body, setBody] = useState('');
    const [files, setFiles] = useState<File[]>([]);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const picker = useRef<HTMLInputElement>(null);

    function submit(value: string) {
        if (value.trim() === '' && files.length === 0) return;

        const data = new FormData();
        data.append('body', value);
        // The server reads `files[]` as a list, so append each file under that one name.
        files.forEach((file) => data.append('files[]', file));

        router.visit(action, {
            data,
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onError: setErrors,
            onHttpException: (response) => {
                if (response.status !== 429) return;

                const seconds = Number(response.headers['retry-after']) || 1;
                const unit = seconds === 1 ? 'second' : 'seconds';
                setErrors({ body: `You're sending too fast. Try again in ${seconds} ${unit}.` });

                // Keep the channel on screen instead of swapping in the error page.
                return false;
            },
            onSuccess: () => {
                setBody('');
                setFiles([]);
                setErrors({});
            },
        });
    }

    const error = Object.values(errors)[0];

    return (
        <>
            <input
                ref={picker}
                type="file"
                multiple
                hidden
                onChange={(event) => {
                    setFiles((current) => [...current, ...Array.from(event.target.files ?? [])].slice(0, 5));
                    event.target.value = '';
                }}
            />
            <ChatComposer
                value={body}
                onChange={(value) => {
                    setBody(value);
                    if (value !== '') {
                        onType?.();
                    }
                }}
                onSubmit={submit}
                isDisabled={processing}
                placeholder={`Message #${channelName}`}
                headerContext={activity}
                status={error ? { type: 'error', message: error } : undefined}
                headerActions={
                    <IconButton
                        icon={<Icon icon="upload" />}
                        label="Attach files"
                        variant="ghost"
                        size="sm"
                        onClick={() => picker.current?.click()}
                    />
                }
                drawer={
                    files.length > 0 && (
                        <ChatComposerDrawer count={files.length} label="Files">
                            <HStack gap={3} wrap="wrap">
                                {files.map((file, index) => (
                                    <Text key={`${file.name}-${index}`} size="sm">
                                        {file.name}
                                    </Text>
                                ))}
                            </HStack>
                        </ChatComposerDrawer>
                    )
                }
            />
        </>
    );
};

export { MessageComposer };
