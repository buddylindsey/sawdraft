#!/usr/bin/env bash
# Run in a fresh Debian container, without the builder's development libraries.
set -euxo pipefail
export DEBIAN_FRONTEND=noninteractive
# The slim image strips /usr/share/doc by default; retain this package's shipped
# examples and notices, as a normal desktop installation does.
printf '%s\n' 'path-include=/usr/share/doc/sawdraft' \
  'path-include=/usr/share/doc/sawdraft/*' > /etc/dpkg/dpkg.cfg.d/zz-sawdraft-smoke-docs
apt-get update
apt-get install -y /packages/*.deb xvfb xauth dbus-x11 libgl1-mesa-dri
dpkg-query --show --showformat='${Package} ${Version} ${Architecture} ${Status}\n' sawdraft
test -x /usr/bin/sawdraft
test -f /usr/share/applications/io.github.buddylindsey.sawdraft.desktop
test -f /usr/share/icons/hicolor/scalable/apps/io.github.buddylindsey.sawdraft.svg
test -f /usr/share/doc/sawdraft/examples/crown-styles.cabinet.json
test -f /usr/share/doc/sawdraft/licenses/LiberationSans-LICENSE.txt
sawdraft --help
sawdraft --generate-demo /tmp/package-demo.cabinet.json
sawdraft --schema > /tmp/project.schema.json
sawdraft --export /tmp/package-demo.cabinet.json /tmp/plans
pdfs=(/tmp/plans/workshop-revision-*.pdf)
test -s "${pdfs[0]}"
mkdir -p /tmp/sawdraft-runtime /evidence
chmod 700 /tmp/sawdraft-runtime
timeout 90 xvfb-run -a -s '-screen 0 1600x1000x24' dbus-run-session -- \
  env XDG_RUNTIME_DIR=/tmp/sawdraft-runtime LIBGL_ALWAYS_SOFTWARE=1 \
  sawdraft --demo --snapshot /evidence/debian-demo.png --view elevation
test -s /evidence/debian-demo.png
apt-get remove -y sawdraft
test ! -e /usr/bin/sawdraft
test ! -e /usr/share/applications/io.github.buddylindsey.sawdraft.desktop
test ! -e /usr/share/icons/hicolor/scalable/apps/io.github.buddylindsey.sawdraft.svg
test -s /tmp/package-demo.cabinet.json
printf '%s\n' 'Debian install, CLI/export, native GUI capture and removal checks passed.'
