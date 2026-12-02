import { AlertDialog } from '@astryxdesign/core/AlertDialog';
import { Button } from '@astryxdesign/core/Button';
import { DropdownMenu } from '@astryxdesign/core/DropdownMenu';
import { HStack } from '@astryxdesign/core/HStack';
import { MoreMenu } from '@astryxdesign/core/MoreMenu';
import { Text } from '@astryxdesign/core/Text';
import { TextArea } from '@astryxdesign/core/TextArea';
import { ToggleButton } from '@astryxdesign/core/ToggleButton';
import { VStack } from '@astryxdesign/core/VStack';
import type { UrlMethodPair } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { useState } from 'react';

import type { Message } from '@/types/models';
import { workspaces } from '@/routes';

/** The emoji people can react with; the server accepts only these. */
const EMOJI = ['👍', '❤️', '😂', '🎉', '👀', '🚀'];

interface Target {
    workspace: string;
    message: Message;
    /** Applies the server's copy of a changed message, which it flashes back as `updated`. */
    onChanged: (message: Message) => void;
}

/**
 * Sends a change and applies the message the server flashes back. Only `unread` reloads, so the
 * channel's loaded history stays as it is.
 */
function send(action: UrlMethodPair, data: Record<string, string>, onChanged: (message: Message) => void) {
    router.visit(action, {
        data,
        preserveScroll: true,
        preserveState: true,
        only: ['unread'],
        onSuccess: (page) => {
            const updated = page.flash.updated;
            if (typeof updated === 'object' && updated !== null) {
                onChanged(updated as Message);
            }
        },
    });
}

function params(workspace: string, message: Message) {
    return { workspace, channel: message.channel_id, message: message.id };
}

/** Each emoji's count, pressed when it includes the reader's, plus a picker to add one. */
const MessageReactions = ({ workspace, message, onChanged, me }: Target & { me: number | undefined }) => {
    const counts = new Map<string, { count: number; mine?: number }>();
    for (const reaction of message.reactions) {
        const entry = counts.get(reaction.emoji) ?? { count: 0 };
        entry.count += 1;
        if (reaction.user_id === me) {
            entry.mine = reaction.id;
        }

        counts.set(reaction.emoji, entry);
    }
    const route = workspaces.channels.messages.reactions;

    function react(emoji: string) {
        send(route.store(params(workspace, message)), { emoji }, onChanged);
    }

    function unreact(reaction: number) {
        send(route.destroy({ ...params(workspace, message), reaction }), {}, onChanged);
    }

    return (
        <HStack gap={1} wrap="wrap" align="center">
            {[...counts].map(([emoji, { count, mine }]) => (
                <ToggleButton
                    key={emoji}
                    size="sm"
                    label={`${emoji} ${count}`}
                    isPressed={mine !== undefined}
                    onPressedChange={() => (mine === undefined ? react(emoji) : unreact(mine))}
                >
                    {`${emoji} ${count}`}
                </ToggleButton>
            ))}
            <DropdownMenu
                hasChevron={false}
                button={{ label: 'Add reaction', variant: 'ghost', size: 'sm' }}
                items={EMOJI.map((emoji) => ({ id: emoji, label: emoji, onClick: () => react(emoji) }))}
            />
        </HStack>
    );
};

/** Edit and delete, for the message's author; the workspace owner may also delete. */
const MessageMenu = ({
    workspace,
    message,
    canEdit,
    canDelete,
    onEdit,
    onDeleted,
}: {
    workspace: string;
    message: Message;
    canEdit: boolean;
    canDelete: boolean;
    onEdit: () => void;
    onDeleted: (id: number) => void;
}) => {
    const [confirming, setConfirming] = useState(false);
    if (!canEdit && !canDelete) {
        return null;
    }

    function destroy() {
        router.visit(workspaces.channels.messages.destroy(params(workspace, message)), {
            preserveScroll: true,
            preserveState: true,
            only: ['unread'],
            onSuccess: () => onDeleted(message.id),
            onFinish: () => setConfirming(false),
        });
    }

    return (
        <>
            <MoreMenu
                label="Message actions"
                size="sm"
                items={[
                    ...(canEdit ? [{ id: 'edit', label: 'Edit', onClick: onEdit }] : []),
                    ...(canDelete
                        ? [
                              {
                                  id: 'delete',
                                  label: 'Delete',
                                  variant: 'destructive' as const,
                                  onClick: () => setConfirming(true),
                              },
                          ]
                        : []),
                ]}
            />
            <AlertDialog
                isOpen={confirming}
                onOpenChange={setConfirming}
                title="Delete this message?"
                description="It and its files disappear for everyone in the channel."
                actionLabel="Delete"
                onAction={destroy}
            />
        </>
    );
};

/** Edits a message's text in place. */
const MessageEditor = ({ workspace, message, onChanged, onDone }: Target & { onDone: () => void }) => {
    const [body, setBody] = useState(message.body);

    function save() {
        if (body.trim() === '' || body === message.body) {
            onDone();
            return;
        }

        send(workspaces.channels.messages.update(params(workspace, message)), { body }, (updated) => {
            onChanged(updated);
            onDone();
        });
    }

    return (
        <VStack gap={2}>
            <TextArea label="Edit message" isLabelHidden value={body} onChange={setBody} />
            <HStack gap={2}>
                <Button variant="primary" size="sm" label="Save" onClick={save} />
                <Button variant="ghost" size="sm" label="Cancel" onClick={onDone} />
            </HStack>
        </VStack>
    );
};

const EditedLabel = () => <Text type="supporting">(edited)</Text>;

export { EditedLabel, MessageEditor, MessageMenu, MessageReactions };
