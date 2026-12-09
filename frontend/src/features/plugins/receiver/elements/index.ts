import type { Name } from '@hestia/ui/host';
import type { ReactNode } from 'react';
import { Badge, Copy, Empty, Image, List, Table, Text } from './content';
import { Button, Checkbox, Input, Select, Slider, Switch } from './controls';
import { Grid, Page, Section, Stack, Tabs } from './layout';
import { Dialog, Frame } from './overlay';
import type { Drawn } from './types';

export { PluginBundle, Source, SourceIcon } from './types';

export const DRAWN: { [N in Name]: (props: Drawn<N>) => ReactNode } = {
  Page,
  Stack,
  Grid,
  Section,
  Tabs,
  Text,
  Table,
  List,
  Badge,
  Image,
  Empty,
  Input,
  Select,
  Switch,
  Checkbox,
  Slider,
  Button,
  Dialog,
  Copy,
  Frame,
};
