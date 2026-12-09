import { definePlugin, Image, Page } from '@hestia/ui';

function Logo() {
  return (
    <Page title="Logo">
      <Image src="https://cdn.example/logo.png" alt="Logo" />
    </Page>
  );
}

export default definePlugin({ pages: { servers: Logo } });
