import { definePlugin, Frame, Page } from '@hestia/ui';

function Chart() {
  return (
    <Page title="Chart">
      <Frame title="Chart" src="assets/chart.html" height={200} />
    </Page>
  );
}

export default definePlugin({ pages: { servers: Chart } });
