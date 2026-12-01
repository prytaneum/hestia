// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { ContentKind, ContentProject, ContentUpdate, ContentVersion, Entry, InstalledContent, SearchQuery, SearchResult, SourceDecl, VersionQuery } from './types';
export type { ContentKind, ContentProject, ContentUpdate, ContentVersion, Entry, InstalledContent, SearchQuery, SearchResult, SourceDecl, VersionQuery } from './types';

uses(table, 'hestia:content');

export function sources(): Promise<Array<SourceDecl>> {
  return invoke(table, 'hestia:content/content-read', 'sources', []) as Promise<Array<SourceDecl>>;
}

export function search(query: SearchQuery): Promise<SearchResult> {
  return invoke(table, 'hestia:content/content-read', 'search', [query]) as Promise<SearchResult>;
}

export function project(source: string, project: string, kind: ContentKind | null): Promise<ContentProject> {
  return invoke(table, 'hestia:content/content-read', 'project', [source, project, kind]) as Promise<ContentProject>;
}

export function versions(query: VersionQuery): Promise<Array<ContentVersion>> {
  return invoke(table, 'hestia:content/content-read', 'versions', [query]) as Promise<Array<ContentVersion>>;
}

export function installed(entry: Entry, kind: ContentKind): Promise<Array<InstalledContent>> {
  return invoke(table, 'hestia:content/content-read', 'installed', [entry, kind]) as Promise<Array<InstalledContent>>;
}

export function checkUpdates(entry: Entry, kind: ContentKind, refresh: boolean): Promise<Array<ContentUpdate>> {
  return invoke(table, 'hestia:content/content-read', 'check-updates', [entry, kind, refresh]) as Promise<Array<ContentUpdate>>;
}
