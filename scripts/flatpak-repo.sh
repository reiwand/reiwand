#!/usr/bin/env bash
set -euo pipefail
IN=${1:?usage: $0 <build-repos-dir> <pages-dir> <out-dir>} SITE=${2:?} OUT=${3:?}
APP=io.github.reiwand.Reiwand
FPR=ED7DBF97B0FDAB342EAFD71B75EB90CABD545C98
KEY=$(dirname "$0")/../packaging/flatpak/repo-key.asc
URL=${PAGES_URL:?}/flatpak
REPO=$SITE/flatpak/repo
FLATHUB=https://dl.flathub.org/repo/flathub.flatpakrepo
MAX_SITE_MB=${MAX_SITE_MB:-900} MAX_FILE_MB=95
BUNDLES=(x86_64:reiwand.flatpak aarch64:reiwand-aarch64.flatpak)

fail() { echo "flatpak-repo: $*" >&2; exit 1; }

GNUPGHOME=$(mktemp -d)
export GNUPGHOME
trap 'rm -rf --one-file-system "$GNUPGHOME"' EXIT
gpg --batch --quiet --import <<<"${FLATPAK_GPG_PRIVATE_KEY:?the signing key is missing}"
gpg --batch --with-colons --list-secret-keys | grep -q "^fpr:::::::::$FPR:" ||
  fail "the secret key is not the repository key $FPR"
gpg --batch --with-colons --show-keys "$KEY" | grep -q "^fpr:::::::::$FPR:" ||
  fail "$KEY is not the public key of $FPR"
gpg --batch --dearmor <"$KEY" >"$GNUPGHOME/repo-key.gpg"
SIGN=(--gpg-sign="$FPR" --gpg-homedir="$GNUPGHOME")

mkdir -p "$REPO" "$OUT"
[ -f "$REPO/config" ] || ostree init --mode=archive-z2 --repo="$REPO"
mkdir -p "$REPO"/{extensions,objects,state,tmp/cache,refs/heads,refs/mirrors,refs/remotes}
declare -A before
for pair in "${BUNDLES[@]}"; do
  arch=${pair%%:*}
  before[$arch]=$(ostree refs --repo="$REPO" | grep "^app/$APP/$arch/" | head -n1 || true)
  [ -z "${before[$arch]}" ] || before[$arch]=$(ostree rev-parse --repo="$REPO" "${before[$arch]}")
done
for pair in "${BUNDLES[@]}"; do
  arch=${pair%%:*}
  test -s "$IN/flatpak-repo-$arch.tar" || fail "$IN/flatpak-repo-$arch.tar is missing"
  mkdir "$GNUPGHOME/$arch"
  tar -C "$GNUPGHOME/$arch" -xf "$IN/flatpak-repo-$arch.tar"
  ref=$(ostree refs --repo="$GNUPGHOME/$arch/repo" | grep "^app/$APP/$arch/") || fail "no $APP for $arch in $IN"
  ostree pull-local --repo="$REPO" "$GNUPGHOME/$arch/repo" "$ref"
  flatpak build-sign --arch="$arch" "${SIGN[@]}" "$REPO" "$APP" "${ref##*/}"
  rm -rf --one-file-system "${GNUPGHOME:?}/$arch"
done
for pair in "${BUNDLES[@]}"; do
  arch=${pair%%:*}
  mapfile -t refs < <(ostree refs --repo="$REPO" | grep "^app/$APP/$arch/")
  [ "${#refs[@]}" -eq 1 ] || fail "expected one branch of $APP for $arch, found: ${refs[*]:-none}"
  [ -z "${before[$arch]}" ] ||
    ostree static-delta generate --repo="$REPO" --from="${before[$arch]}" --to="${refs[0]}"
done
BRANCH=${refs[0]##*/}
flatpak build-update-repo "${SIGN[@]}" --title=Reiwand --default-branch="$BRANCH" \
  --prune --prune-depth=0 "$REPO"

GPGKEY=$(base64 -w0 <"$GNUPGHOME/repo-key.gpg")
cat >"$SITE/flatpak/reiwand.flatpakrepo" <<EOF
[Flatpak Repo]
Title=Reiwand
Url=$URL/repo/
Homepage=https://github.com/${GH_REPO:-reiwand/reiwand}
Comment=Animated, scene and web wallpapers for the desktop
DefaultBranch=$BRANCH
RuntimeRepo=$FLATHUB
GPGKey=$GPGKEY
EOF
cat >"$SITE/flatpak/$APP.flatpakref" <<EOF
[Flatpak Ref]
Name=$APP
Branch=$BRANCH
Title=Reiwand
Url=$URL/repo/
SuggestRemoteName=reiwand
RuntimeRepo=$FLATHUB
IsRuntime=false
GPGKey=$GPGKEY
EOF
touch "$SITE/.nojekyll"

pids=()
for pair in "${BUNDLES[@]}"; do
  arch=${pair%%:*} bundle=${pair#*:}
  flatpak build-bundle --arch="$arch" --repo-url="$URL/repo/" --runtime-repo="$FLATHUB" \
    --gpg-keys="$GNUPGHOME/repo-key.gpg" "$REPO" "$OUT/$bundle" "$APP" "$BRANCH" &
  pids+=("$!")
done
for pid in "${pids[@]}"; do wait "$pid"; done

big=$(find "$SITE" -path "$SITE/.git" -prune -o -type f -size +"${MAX_FILE_MB}"M -print)
[ -z "$big" ] || fail "files over $MAX_FILE_MB MB cannot go to Pages: $big"
mb=$(du -sm --exclude=.git "$SITE" | cut -f1)
[ "$mb" -le "$MAX_SITE_MB" ] || fail "the Pages site would weigh $mb MB, over $MAX_SITE_MB MB"
echo "flatpak-repo: $BRANCH of $APP for ${#BUNDLES[@]} architectures, site $mb MB"
