import type { ReactNode } from 'react';
import { Body, Button as EmailButton, Container, Head, Heading, Html, Link, Preview, Section, Text } from 'react-email';

import { theme } from './theme';

const { color, radius, font, size } = theme;

// Laravel renders each view twice, once as HTML and once to convert to the plain-text body, with `mail_text`
// true the second time. Markup between these tags shows only in the HTML...
const htmlOnly = (children: ReactNode) => (
    <>
        {'{% if not mail_text %}'}
        {children}
        {'{% endif %}'}
    </>
);

export const Layout = ({
    preview,
    reason = "You're getting this email because you have an account.",
    children,
}: {
    preview: string;
    reason?: string;
    children: ReactNode;
}) => (
    <Html lang="en">
        <Head />
        <Body style={{ backgroundColor: color.body, fontFamily: font.body, margin: 0, padding: '32px 12px' }}>
            {htmlOnly(<Preview>{preview}</Preview>)}
            <Container style={{ maxWidth: 560 }}>
                <Section style={{ padding: '0 4px 20px' }}>
                    <Link href="{{ app_url }}" style={{ color: color.text, textDecoration: 'none' }}>
                        {htmlOnly(
                            <span
                                style={{
                                    backgroundColor: color.accent,
                                    borderRadius: radius.element,
                                    color: color.onAccent,
                                    display: 'inline-block',
                                    fontSize: size.base,
                                    fontWeight: 700,
                                    height: 28,
                                    lineHeight: '28px',
                                    marginRight: 8,
                                    textAlign: 'center',
                                    verticalAlign: 'middle',
                                    width: 28,
                                }}
                            >
                                C
                            </span>,
                        )}
                        <span style={{ fontSize: size.lg, fontWeight: 600, verticalAlign: 'middle' }}>Converse</span>
                    </Link>
                </Section>
                <Section
                    style={{
                        backgroundColor: color.surface,
                        border: `1px solid ${color.border}`,
                        borderRadius: radius.container,
                        // Every block ends with a bottom margin, so the card's bottom padding is shorter...
                        padding: '32px 32px 12px',
                    }}
                >
                    {children}
                </Section>
                <Text style={{ color: color.textSecondary, fontSize: size.sm, margin: '20px 4px 0' }}>
                    &copy; Converse. {reason}
                </Text>
            </Container>
        </Body>
    </Html>
);

export const Title = ({ children }: { children: ReactNode }) => (
    <Heading
        as="h1"
        style={{ color: color.text, fontSize: size.xl, fontWeight: 600, lineHeight: 1.4, margin: '0 0 16px' }}
    >
        {children}
    </Heading>
);

export const Paragraph = ({ children, secondary = false }: { children: ReactNode; secondary?: boolean }) => (
    <Text
        style={{
            color: secondary ? color.textSecondary : color.text,
            fontSize: secondary ? size.sm : size.base,
            lineHeight: 1.6,
            margin: '0 0 16px',
        }}
    >
        {children}
    </Text>
);

export const Panel = ({ children }: { children: ReactNode }) => (
    <Section
        style={{
            backgroundColor: color.muted,
            borderRadius: radius.element,
            color: color.text,
            fontSize: size.base,
            lineHeight: 1.6,
            margin: '0 0 24px',
            padding: '12px 16px',
        }}
    >
        {children}
    </Section>
);

export const Button = ({ href, children }: { href: string; children: ReactNode }) => (
    <Section style={{ margin: '0 0 24px' }}>
        <EmailButton
            href={href}
            style={{
                backgroundColor: color.accent,
                borderRadius: radius.element,
                color: color.onAccent,
                fontSize: size.base,
                fontWeight: 600,
                padding: '10px 18px',
            }}
        >
            {children}
        </EmailButton>
    </Section>
);

/** Fine print under the body with the link spelled out, for clients that hide or break buttons. */
export const Subcopy = ({ url }: { url: string }) => (
    <Section style={{ borderTop: `1px solid ${color.border}`, marginTop: 24, paddingTop: 16 }}>
        <Paragraph secondary>
            If the button doesn't work, paste this URL into your browser:{' '}
            <Link href={url} style={{ color: color.textSecondary, wordBreak: 'break-all' }}>
                {url}
            </Link>
        </Paragraph>
    </Section>
);
