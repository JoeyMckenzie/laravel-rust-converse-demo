import { HStack } from '@astryxdesign/core/HStack';
import { Text } from '@astryxdesign/core/Text';
import { colorVars, radiusVars } from '@astryxdesign/core/theme/tokens.stylex';
import * as stylex from '@stylexjs/stylex';

const styles = stylex.create({
    mark: {
        alignItems: 'center',
        backgroundColor: colorVars['--color-accent'],
        borderRadius: radiusVars['--radius-element'],
        color: colorVars['--color-on-accent'],
        display: 'flex',
        fontWeight: 700,
        height: 28,
        justifyContent: 'center',
        width: 28,
    },
});

const Brand = () => {
    return (
        <HStack gap={2} align="center">
            <span aria-hidden {...stylex.props(styles.mark)}>
                C
            </span>
            <Text weight="semibold" size="lg">
                Converse
            </Text>
        </HStack>
    );
};

export { Brand };
