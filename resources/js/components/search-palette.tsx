import { Button } from '@astryxdesign/core/Button';
import { CommandPalette, CommandPaletteInput } from '@astryxdesign/core/CommandPalette';
import { Icon } from '@astryxdesign/core/Icon';
import type { SearchSource } from '@astryxdesign/core/Typeahead';
import { router } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';

import type { Channel, Workspace } from '@/types/models';
import { workspaces } from '@/routes';

/** ⌘K: search the workspace's messages, or jump to a channel by name. */
const SearchPalette = ({ workspace, channels }: { workspace: Workspace; channels: Channel[] }) => {
    const [isOpen, setIsOpen] = useState(false);

    useEffect(() => {
        const open = (event: KeyboardEvent) => {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                setIsOpen(true);
            }
        };
        document.addEventListener('keydown', open);

        return () => document.removeEventListener('keydown', open);
    }, []);

    const source = useMemo<SearchSource>(
        () => ({
            search(query: string) {
                const terms = query.trim();
                if (terms === '') {
                    return [];
                }

                const matching = channels
                    .filter((channel) => channel.name.includes(terms.toLowerCase()))
                    .map((channel) => ({ id: `channel:${channel.id}`, label: `# ${channel.name}` }));

                return [{ id: `search:${terms}`, label: `Search messages for “${terms}”` }, ...matching];
            },
            bootstrap() {
                return [];
            },
        }),
        [channels],
    );

    function go(value: string) {
        setIsOpen(false);
        const [kind, rest] = [value.slice(0, value.indexOf(':')), value.slice(value.indexOf(':') + 1)];
        const params = { workspace: workspace.slug };

        if (kind === 'channel') {
            router.visit(workspaces.channels.show({ ...params, channel: rest }));
        } else {
            router.visit(workspaces.search.index(params), { data: { q: rest } });
        }
    }

    return (
        <>
            <Button
                variant="ghost"
                size="sm"
                label="Search messages"
                icon={<Icon icon="search" />}
                onClick={() => setIsOpen(true)}
            />
            <CommandPalette
                isOpen={isOpen}
                onOpenChange={setIsOpen}
                onValueChange={go}
                searchSource={source}
                label="Search Converse"
                input={<CommandPaletteInput label="Search" placeholder={`Search ${workspace.name}…`} />}
                emptyBootstrapText="Type to search messages and channels"
            />
        </>
    );
};

export { SearchPalette };
