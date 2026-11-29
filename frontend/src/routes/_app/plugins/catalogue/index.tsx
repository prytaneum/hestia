import { createFileRoute } from '@tanstack/react-router';
import { CataloguePage } from '@/features/plugins';

export const Route = createFileRoute('/_app/plugins/catalogue/')({
  component: CataloguePage,
});
