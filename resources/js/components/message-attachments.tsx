import { HStack } from '@astryxdesign/core/HStack';
import { Link } from '@astryxdesign/core/Link';
import { Text } from '@astryxdesign/core/Text';
import { VStack } from '@astryxdesign/core/VStack';
import { colorVars, radiusVars } from '@astryxdesign/core/theme/tokens.stylex';
import * as stylex from '@stylexjs/stylex';

import type { AttachmentSummary } from '@/types/generated';
import { attachments as attachmentRoutes } from '@/routes';

const styles = stylex.create({
    thumbnail: {
        borderColor: colorVars['--color-border'],
        borderRadius: radiusVars['--radius-element'],
        borderStyle: 'solid',
        borderWidth: 1,
        display: 'block',
        maxHeight: 240,
        maxWidth: 320,
        objectFit: 'cover',
    },
});

function readableSize(bytes: number) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

const MessageAttachments = ({ attachments }: { attachments: AttachmentSummary[] }) => {
    const images = attachments.filter((attachment) => attachment.content_type?.startsWith('image/'));
    const files = attachments.filter((attachment) => !images.includes(attachment));

    return (
        <VStack gap={2}>
            {images.length > 0 && (
                <HStack gap={2} wrap="wrap">
                    {images.map((image) => (
                        // Attachments are served by Rust, not Inertia pages, so plain anchors avoid an Inertia visit.
                        <a
                            key={image.id}
                            href={attachmentRoutes.show({ attachment: image.id }).url}
                            target="_blank"
                            rel="noreferrer"
                        >
                            <img
                                src={attachmentRoutes.thumbnail.show({ attachment: image.id }).url}
                                alt={image.name}
                                loading="lazy"
                                {...stylex.props(styles.thumbnail)}
                            />
                        </a>
                    ))}
                </HStack>
            )}
            {files.map((file) => (
                <HStack key={file.id} gap={2}>
                    <Link as="a" href={attachmentRoutes.show({ attachment: file.id }).url} target="_blank">
                        {file.name}
                    </Link>
                    <Text color="secondary" size="sm">
                        {readableSize(file.size)}
                    </Text>
                </HStack>
            ))}
        </VStack>
    );
};

export { MessageAttachments };
