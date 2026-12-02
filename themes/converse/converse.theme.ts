// The converse theme. `astryx experimental theme editor` wrote this file once and never changes it again.
// The checked settings live in converse.settings.json and the generated converse.settings.ts;
// change them with `astryx experimental theme editor set converse ...`. Add your own changes below: they win over the settings.
import {defineTheme} from '@astryxdesign/core/theme';
import {converseSettings} from './converse.settings';

export const converseTheme = defineTheme({
  extends: converseSettings,
  name: 'converse',
});
