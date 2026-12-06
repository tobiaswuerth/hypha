export type Place = [number, number];

export interface Group {
  id: string;
  panels: string[];
  active: string;
  folded: boolean;
}

export interface Split {
  id: string;
  split: 'row' | 'column';
  sizes: number[];
  children: Area[];
}

export type Area = Split | Group;

export interface Layout {
  version: number;
  root: Area;
  hidden?: string[];
}

export type Zone = 'center' | 'left' | 'right' | 'top' | 'bottom';

export interface Bounds {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface Arrangement {
  layout: unknown;
  source: string;
  message: string;
}

export interface Drop {
  group: string;
  zone: Zone;
}

export interface Moving {
  panel: string;
  from: Place;
  at: Place;
  over: Element | null;
  live: boolean;
  target: Drop | null;
  where: string;
  queued: boolean;
}

export interface Sizing {
  split: string;
  index: number;
  row: boolean;
  from: number;
  unit: number;
  least: number;
  sizes: [number, number];
  now: [number, number];
  before: HTMLElement;
  after: HTMLElement;
  at: number;
  queued: boolean;
}
