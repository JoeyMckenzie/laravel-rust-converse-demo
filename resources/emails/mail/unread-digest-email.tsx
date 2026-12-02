import { Link } from 'react-email';

import { Layout, Panel, Paragraph, Title } from '../_components/layout';
import { theme } from '../_components/theme';

const UnreadDigestEmail = () => (
    <Layout preview="You have {{ total }} unread messages in Converse">
        <Title>Hi {'{{ name }}'},</Title>
        <Paragraph>You have {'{{ total }}'} unread messages waiting for you:</Paragraph>
        <Panel>
            {'{% for line in lines %}'}
            <div style={{ padding: '4px 0' }}>
                <Link href="{{ line.url }}" style={{ color: theme.color.text, fontWeight: 600 }}>
                    #{'{{ line.channel }}'}
                </Link>{' '}
                <span style={{ color: theme.color.textSecondary }}>in {'{{ line.workspace }}'}:</span>{' '}
                {'{{ line.unread }}'} unread
            </div>
            {'{% endfor %}'}
        </Panel>
    </Layout>
);

export default UnreadDigestEmail;
