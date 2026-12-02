import { Center } from '@astryxdesign/core/Center';
import { HStack } from '@astryxdesign/core/HStack';
import { Text } from '@astryxdesign/core/Text';
import { colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import * as stylex from '@stylexjs/stylex';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const styles = stylex.create({
    page: {
        backgroundColor: colorVars['--color-background-body'],
        minHeight: '100dvh',
    },
    status: {
        borderInlineEndColor: colorVars['--color-border'],
        borderInlineEndStyle: 'solid',
        borderInlineEndWidth: 1,
        paddingInlineEnd: spacingVars['--spacing-4'],
    },
});

const Error = ({ error }: Props) => {
    return (
        <Center xstyle={styles.page}>
            <HStack gap={4} align="center">
                <Text size="lg" weight="medium" xstyle={styles.status}>
                    {error.status}
                </Text>
                <Text color="secondary">{error.message}</Text>
            </HStack>
        </Center>
    );
};

export default Error;
