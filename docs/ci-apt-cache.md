# CI: cache the apt packages (draft for issue #131)

Status: draft, not applied. Agents cannot push `.github/workflows/*`, so a maintainer pastes the
step below into each workflow. Last revised 2026-11-29.

Why: on 2026-11-11 every Ubuntu package host was unreachable from GitHub runners for hours, and
the mirror fallback in the workflows cannot help when all hosts are down. With a warm cache the
job never talks to apt.

## The step

Replace each "Install build dependencies" step (same `PKGS` per workflow; `ci.yml`,
`claude-fix.yml`, `ai-eval.yml`, `builds.yml`, `release.yml`, `packaging-lint.yml`) with this
pair. Pin `actions/cache` by SHA like the other actions in `release.yml`.

```yaml
      - name: Restore apt debs
        id: aptdebs
        uses: actions/cache@v4   # pin by SHA
        with:
          path: ~/apt-debs
          # The image version changes whenever the runner's package set does.
          key: apt-debs-${{ runner.os }}-${{ runner.arch }}-${{ env.ImageVersion }}-${{ hashFiles('.github/workflows/ci.yml') }}-v1
      - name: Install build dependencies
        run: |
          PKGS="libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev"
          # 1. Everything already on the runner image: nothing to do.
          # shellcheck disable=SC2086
          if dpkg -s $PKGS >/dev/null 2>&1; then exit 0; fi
          # 2. Cache hit: install the saved debs, no apt-get update, no network.
          if ls ~/apt-debs/*.deb >/dev/null 2>&1; then
            sudo dpkg -i ~/apt-debs/*.deb && exit 0
          fi
          # 3. Miss: install as before (mirror fallback + retries), keeping the downloaded debs.
          mkdir -p ~/apt-debs/partial
          # ...the existing mirror / apt-get update retry lines go here unchanged...
          # shellcheck disable=SC2086
          sudo apt-get -o Acquire::Retries=3 -o Dir::Cache::archives="$HOME/apt-debs" \
            install -y --no-install-recommends $PKGS
          sudo chown -R "$USER" ~/apt-debs
```

`actions/cache` saves `~/apt-debs` at the end of a successful job on a miss. The debs hold only
what the image lacked, so the key includes the image version. Extra packages (nfpm helpers,
flatpak, riscv64 cross) go in `PKGS` and change the key via the workflow file hash.

## Acceptance test (to run once when applying)

Add a throwaway job that, after a warm run, does
`echo 'Acquire::http::Proxy "http://127.0.0.1:9";' | sudo tee /etc/apt/apt.conf.d/99dead`
before the step: it must still pass with the cache hit. Build time should not rise (the step is
faster on a hit).
