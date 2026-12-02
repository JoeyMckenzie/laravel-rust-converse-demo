export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Workspace {
    id: number;
    name: string;
    slug: string;
    owner_id: number;
    created_at: string;
    updated_at: string;
}

export interface Channel {
    id: number;
    workspace_id: number;
    name: string;
    topic: string | null;
    created_at: string;
    updated_at: string;
}

export interface Member extends User {
    join: { role: 'owner' | 'member'; created_at: string; updated_at: string };
}

export interface Attachment {
    id: number;
    message_id: number;
    name: string;
    content_type: string | null;
    size: number;
    created_at: string;
    updated_at: string;
}

export interface Reaction {
    id: number;
    message_id: number;
    user_id: number;
    emoji: string;
    created_at: string;
    updated_at: string;
}

export interface Message {
    id: number;
    channel_id: number;
    user_id: number;
    body: string;
    edited_at: string | null;
    created_at: string;
    updated_at: string;
    user: User;
    attachments: Attachment[];
    reactions: Reaction[];
}

/** Unread messages per channel ID; channels with nothing unread are absent. */
export type UnreadCounts = Record<string, number>;

/** One page of an infinite scroll prop; Inertia merges later pages into `data`. */
export interface ScrollPage<T> {
    data: T[];
}

export interface Invitation {
    id: number;
    workspace_id: number;
    inviter_id: number;
    email: string;
    expires_at: string;
    accepted_at: string | null;
    created_at: string;
    updated_at: string;
}
