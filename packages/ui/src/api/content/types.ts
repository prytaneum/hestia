// Generated from the WIT by scripts/gen-wire.sh. Do not edit.

export interface AddItem {
  project: string;
  version: string;
  url: string;
  source: string;
}

export interface Artifact {
  url: string;
  filename: string;
  size: bigint;
  checksum: Checksum | null;
  unhashed: boolean;
}

export interface Checksum {
  algorithm: HashAlgorithm;
  hex: string;
}

export interface ContentDependency {
  projectId: string;
  versionId: string;
  kind: DependencyKind;
}

export interface ContentFile {
  artifact: Artifact;
  primary: boolean;
}

export type ContentKind = 'mod' | 'modpack' | 'resource-pack' | 'shader' | 'data-pack' | 'plugin' | 'behavior-pack';

export interface ContentProject {
  source: string;
  id: string;
  slug: string;
  kind: ContentKind;
  kinds: Array<ContentKind>;
  title: string;
  description: string;
  body: string;
  author: string;
  categories: Array<string>;
  downloads: bigint;
  follows: bigint;
  iconUrl: string;
  gallery: Array<GalleryImage>;
  clientSide: SideSupport;
  serverSide: SideSupport;
}

export interface ContentUpdate {
  kind: ContentKind;
  title: string;
  held: boolean;
  filename: string;
  projectId: string;
  currentVersionId: string;
  currentVersionNumber: string;
  latestVersionId: string;
  latestVersionNumber: string;
  updatable: boolean;
}

export interface ContentVersion {
  source: string;
  id: string;
  projectId: string;
  name: string;
  versionNumber: string;
  channel: ReleaseChannel;
  gameVersions: Array<string>;
  loaders: Array<string>;
  featured: boolean;
  datePublished: string;
  downloads: bigint;
  files: Array<ContentFile>;
  dependencies: Array<ContentDependency>;
}

export type DependencyKind = 'required' | 'optional' | 'incompatible' | 'embedded';

export type Edition = 'java' | 'bedrock';

export interface Entry {
  kind: EntryKind;
  id: string;
}

export type EntryKind = 'server' | 'instance';

export interface GalleryImage {
  url: string;
  featured: boolean;
  title: string;
  description: string;
}

export type HashAlgorithm = 'sha1' | 'sha256' | 'sha512';

export interface Installed {
  items: Array<InstalledContent>;
  failures: Array<string>;
}

export interface InstalledContent {
  kind: ContentKind;
  source: string;
  projectId: string;
  slug: string;
  title: string;
  versionId: string;
  versionNumber: string;
  filename: string;
  sha1: string;
  url: string;
  origin: string;
  enabled: boolean;
  held: boolean;
  worlds: Array<string>;
}

export type ReleaseChannel = 'release' | 'beta' | 'alpha';

export interface SearchQuery {
  source: string;
  kind: ContentKind;
  query: string;
  loaders: Array<string>;
  gameVersion: string | null;
  categories: Array<string>;
  sort: SearchSort;
  limit: number;
  offset: number;
}

export interface SearchResult {
  hits: Array<ContentProject>;
  offset: number;
  limit: number;
  total: number;
}

export type SearchSort = 'relevance' | 'downloads' | 'follows' | 'newest' | 'updated';

export type SideSupport = 'required' | 'optional' | 'unsupported' | 'unknown';

export interface SourceDecl {
  id: string;
  name: string;
  kinds: Array<ContentKind>;
  editions: Array<Edition>;
}

export interface VersionQuery {
  source: string;
  project: string;
  loaders: Array<string>;
  gameVersion: string | null;
}
