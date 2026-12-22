// Copyright (c) 2026 Kevin J. Rice
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const workflow = () => readFileSync('.github/workflows/maven.yml', 'utf8');

// Given the Maven workflow, when read, then release is tag-only and every action is pinned.
test('Maven publishing is tag-only, protected, pinned and local to this repository', () => {
  const text = workflow();
  assert.match(text, /tags: \['v\*'\]/);
  assert.match(text, /workflow_dispatch:/);
  const publish = text.split('\n  publish:\n')[1];
  assert.ok(publish);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /needs: replay/);
  assert.match(publish, /Maven Central secrets are not set/);
  assert.match(publish, /already on Maven Central/);
  for (const line of text.split('\n').filter((value) => /uses:/.test(value))) {
    assert.match(line, /uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
});

// Given the C release targets, when Maven builds and replays, then both matrices match them.
test('Maven builds and replays all C release targets', () => {
  const targets = (text) => [...text.matchAll(/- target: (\S+)/g)].map((match) => match[1]);
  const source = readFileSync('.github/workflows/c-release.yml', 'utf8');
  const text = workflow();
  const expected = targets(source);
  assert.equal(expected.length, 5);
  assert.deepEqual(targets(text), [...expected, ...expected]);
  assert.match(text, /merge-multiple: true/);
  assert.match(text, /for test in LoaderTest ErrorTest ReplayTest CoverageTest/);
  assert.match(text, /com\.ricemath\.hthx\.\$test/);
});
