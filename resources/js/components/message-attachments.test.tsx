import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vite-plus/test';

import { MessageAttachments } from '@/components/message-attachments';
import type { Attachment } from '@/types/models';

function attachment(id: number, name: string, contentType: string | null, size: number): Attachment {
    return {
        id,
        message_id: 1,
        name,
        content_type: contentType,
        size,
        created_at: '2026-01-01T00:00:00Z',
        updated_at: '2026-01-01T00:00:00Z',
    };
}

describe('MessageAttachments', () => {
    it('shows images as thumbnails that open the original', () => {
        render(<MessageAttachments attachments={[attachment(4, 'diagram.png', 'image/png', 2048)]} />);

        const image = screen.getByRole<HTMLImageElement>('img', { name: 'diagram.png' });
        expect(image.getAttribute('src')).toBe('/attachments/4/thumbnail');
        expect(image.closest('a')?.getAttribute('href')).toBe('/attachments/4');
        expect(screen.queryByText('2 KB')).toBeNull();
    });

    it('lists other files, including ones without a content type, as download links', () => {
        render(
            <MessageAttachments
                attachments={[attachment(5, 'notes.txt', 'text/plain', 10), attachment(6, 'blob', null, 10)]}
            />,
        );

        expect(screen.queryByRole('img')).toBeNull();
        expect(screen.getByRole('link', { name: 'notes.txt' }).getAttribute('href')).toBe('/attachments/5');
        expect(screen.getByRole('link', { name: 'blob' }).getAttribute('href')).toBe('/attachments/6');
    });

    it.each([
        [1023, '1023 B'],
        [1024, '1 KB'],
        [1536, '2 KB'],
        [1024 * 1024, '1.0 MB'],
        [1.5 * 1024 * 1024, '1.5 MB'],
    ])('labels a %i byte file as %s', (size, label) => {
        render(<MessageAttachments attachments={[attachment(7, 'report.pdf', 'application/pdf', size)]} />);

        expect(screen.getByText(label)).toBeTruthy();
    });
});
