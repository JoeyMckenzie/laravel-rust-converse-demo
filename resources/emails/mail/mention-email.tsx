import { Button, Layout, Panel, Paragraph, Title } from '../_components/layout';

const MentionEmail = () => (
    <Layout preview="{{ author }} mentioned you in #{{ channel }}">
        <Title>Hi {'{{ name }}'},</Title>
        <Paragraph>
            {'{{ author }}'} mentioned you in <strong>#{'{{ channel }}'}</strong> in {'{{ workspace }}'}:
        </Paragraph>
        <Panel>
            <span style={{ whiteSpace: 'pre-wrap' }}>{'{{ body }}'}</span>
        </Panel>
        <Button href="{{ url }}">Open #{'{{ channel }}'}</Button>
    </Layout>
);

export default MentionEmail;
