import { createFileRoute } from '@tanstack/react-router';

import { WardrobePage } from '@/features/skins';

export const Route = createFileRoute('/skins')({ component: WardrobePage });
