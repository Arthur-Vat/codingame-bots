import { describe, expect, it } from 'vitest';
import {
  emptyFrameFor,
  ownEntry,
  renderers,
  resultDetailFor,
  seatNamesFor,
  themesFor,
  thumbFor,
} from './registry';
import { BoardThumb } from '../BoardThumb';
import { IceAndFireThumb } from './ice-and-fire/Thumb';

describe('the registry lookups', () => {
  it('find the entries of a registered game', () => {
    expect(renderers['uttt']).toBeTypeOf('function');
    expect(emptyFrameFor('uttt')).toBeTypeOf('object');
    expect(resultDetailFor('uttt', { nope: true })).toBeNull();
  });

  it('find the entries of Ice and Fire, which has a board', () => {
    expect(renderers['ice-and-fire']).toBeTypeOf('function');
    expect(emptyFrameFor('ice-and-fire')).toBeTypeOf('object');
    expect(resultDetailFor('ice-and-fire', { nope: true })).toBeNull();
  });

  it("give each game its card picture, and an unknown game the first game's", () => {
    expect(thumbFor('uttt')).toBe(BoardThumb);
    expect(thumbFor('ice-and-fire')).toBe(IceAndFireThumb);
    for (const id of ['nope', 'constructor', '__proto__']) expect(thumbFor(id)).toBe(BoardThumb);
  });

  it('find nothing for an unknown game, and nothing a plain object inherits', () => {
    for (const id of ['nope', '', 'constructor', '__proto__', 'toString', 'hasOwnProperty']) {
      expect(renderers[id], id).toBeUndefined();
      expect(emptyFrameFor(id), id).toBeUndefined();
      expect(resultDetailFor(id, {}), id).toBeNull();
    }
  });

  it('names the seats of Ice and Fire, and keeps X and O for the rest', () => {
    expect(seatNamesFor('ice-and-fire')).toEqual(['Red', 'Blue']);
    for (const id of ['uttt', 'nope', 'constructor', '__proto__']) {
      expect(seatNamesFor(id), id).toEqual(['X', 'O']);
    }
  });

  it('offers Ice and Fire a pieces and a board theme, and no other game any', () => {
    const offered = themesFor('ice-and-fire')!;
    expect(offered.pieces.default).toBe('lava');
    expect(offered.board.default).toBe('scandinavian');
    expect(offered.pieces.options.map((o) => o.label)).toEqual([
      'Lava and glacier',
      'Storybook',
      'Ink and watercolour',
      'Japanese print',
      'Bauhaus',
      'Scandinavian minimal',
      'Art deco',
      'Slate',
      'Chess club',
      'Staff map',
      'Origami',
      'Greek vase',
      'Stained glass',
      'Kupka',
      'Klimt',
      'Azulejos',
      'Pixels',
      'Art nouveau',
    ]);
    expect(offered.board.options.map((o) => o.id)).toEqual([
      'scandinavian',
      'storybook',
      'lava',
      'watercolour',
      'japanese',
      'bauhaus',
      'deco',
      'slate',
      'chess',
      'staff',
      'origami',
      'greek',
      'glass',
      'kupka',
      'klimt',
      'azulejo',
      'pixel',
      'metro',
    ]);
    // The gallery shows each by drawings that exist, and the pieces on the chosen board's ground.
    for (const option of [...offered.pieces.options, ...offered.board.options]) {
      expect(option.preview.length, option.id).toBeGreaterThan(1);
      for (const url of option.preview) expect(url, option.id).toMatch(/\.svg/);
    }
    for (const option of offered.board.options) {
      expect(option.preview, option.id).toHaveLength(12);
      expect(option.ground, option.id).toMatch(/\.svg/);
    }
    for (const id of ['uttt', 'nope', 'constructor', '__proto__']) {
      expect(themesFor(id), id).toBeUndefined();
    }
  });

  it('own entries only, for any map', () => {
    const map = { a: 1 };
    expect(ownEntry(map, 'a')).toBe(1);
    expect(ownEntry(map, 'constructor')).toBeUndefined();
    expect(ownEntry(map, '__proto__')).toBeUndefined();
  });
});
