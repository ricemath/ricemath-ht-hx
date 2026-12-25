// Copyright (c) 2026 Kevin J. Rice
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const workflow = readFileSync('.github/workflows/nuget.yml', 'utf8');

// Given nuget.yml, when read, then only a v* tag publishes, from the environment nuget.
test('NuGet publishing is tag-only, protected and skips an existing version', () => {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.split('\n  publish:\n')[1];
  assert.ok(publish);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: nuget\n/);
  assert.match(publish, /needs: replay/);
  assert.match(publish, /secret NUGET_API_KEY is not set/);
  assert.match(publish, /already on NuGet/);
  assert.equal(workflow.split('dotnet nuget push').length, 2, 'only one step pushes');
});

// Given nuget.yml, when read, then each action has a full commit id and none is from another repository's workflow.
test('NuGet workflow pins every action and calls no workflow of another repository', () => {
  const lines = workflow.split('\n').filter((value) => /uses:/.test(value));
  assert.ok(lines.length > 0);
  for (const line of lines) {
    assert.match(line, /uses: [\w-]+\/[\w-]+@[0-9a-f]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
});

// Given the C release targets, when the package is built and replayed, then both matrices cover them.
test('NuGet builds and replays all C release targets', () => {
  const targets = (text) => [...text.matchAll(/- target: (\S+)/g)].map((match) => match[1]);
  const source = [...new Set(targets(readFileSync('.github/workflows/c-release.yml', 'utf8')))];
  assert.equal(source.length, 6);
  const native = workflow.split('\n  package:\n')[0];
  const replay = workflow.split('\n  replay:\n')[1].split('\n  publish:\n')[0];
  assert.deepEqual(targets(native), source);
  assert.deepEqual(targets(replay), source);
  for (const rid of ['linux-x64', 'linux-arm64', 'osx-x64', 'osx-arm64', 'win-x64']) {
    assert.match(native, new RegExp(`rid: ${rid}\\n`));
  }
});

// Given the project file, when read, then it has the package fields and no package dependency.
test('package project has the metadata and the version of Cargo.toml', () => {
  const project = readFileSync('csharp/src/RiceMath.HtHx.csproj', 'utf8');
  const cargo = readFileSync('Cargo.toml', 'utf8');
  const version = /^version = "([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(version);
  assert.match(project, new RegExp(`<Version>${version.replaceAll('.', '\\.')}</Version>`));
  assert.match(project, /<PackageId>RiceMath\.HtHx<\/PackageId>/);
  assert.match(project, /<PackageLicenseExpression>MIT OR Apache-2\.0<\/PackageLicenseExpression>/);
  assert.match(project, /<PackageProjectUrl>https:\/\/ricemath\.com<\/PackageProjectUrl>/);
  assert.match(project, /<RepositoryUrl>https:\/\/github\.com\/ricemath\/ricemath-ht-hx<\/RepositoryUrl>/);
  assert.match(project, /<PackageReadmeFile>README\.md<\/PackageReadmeFile>/);
  assert.doesNotMatch(project, /<PackageReference/);
});
