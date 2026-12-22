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

// Given edits to publication guards, when checked, then unsafe workflows are rejected.
test('publication guard checks reject manual publishing, short pins and external workflows', () => {
  const text = workflow();
  const guards = (value) => {
    assert.match(value, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
    assert.match(value, /environment: maven-central/);
    for (const line of value.split('\n').filter((entry) => /uses:/.test(entry))) {
      assert.match(line, /uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # /);
      assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
    }
  };
  guards(text);
  for (const [old, replacement] of [
    ["if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')", 'if: always()'],
    ['environment: maven-central', 'environment: other'],
    ['checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'checkout@main'],
    ['actions/checkout@', 'ricemath/checkout@'],
    ['actions/checkout@', 'other/repo/.github/workflows/build.yml@'],
  ]) {
    assert.ok(text.includes(old));
    assert.throws(() => guards(text.replace(old, replacement)), assert.AssertionError);
  }
});
