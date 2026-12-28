// Copyright (c) 2026 Kevin J. Rice
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const workflow = readFileSync('.github/workflows/nuget.yml', 'utf8');

// Given nuget.yml, when read, then it uploads the artifact nuget-package and has no publish step and no key.
test('NuGet workflow uploads the artifact and publishes nothing', () => {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  assert.match(workflow, /name: nuget-package\n/);
  assert.doesNotMatch(workflow, /dotnet nuget push|NUGET_API_KEY|api-key|secrets\./);
  assert.doesNotMatch(workflow, /\n  publish:/);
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

// Given the C release targets, when the package is built, then the matrix covers the five package platforms.
test('NuGet builds the native file of each platform and packs it with the script', () => {
  for (const rid of ['linux-x64', 'linux-arm64', 'osx-x64', 'osx-arm64', 'win-x64']) {
    assert.match(workflow, new RegExp(`rid: ${rid}\\n`));
  }
  assert.match(workflow, /run: bash csharp\/pack\.sh target\/csharp\/native/);
});

// Given gate.sh, when read, then its C# step runs the pack script.
test('gate runs csharp/pack.sh', () => {
  assert.match(readFileSync('tools/gate.sh', 'utf8'), /^bash csharp\/pack\.sh$/m);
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
