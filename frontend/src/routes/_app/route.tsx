import { createFileRoute } from '@tanstack/react-router';

import { AppLayout } from '@/app/app-layout';

export const Route = createFileRoute('/_app')({ component: AppLayout });
