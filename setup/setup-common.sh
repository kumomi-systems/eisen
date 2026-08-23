## SPDX-License-Identifier: GPL-3.0-or-later
## Copyright (c) Kumomi Systems 2026

#!/usr/bin/env bash

EISEN_ROOT=$(git rev-parse --show-toplevel)
cd $EISEN_ROOT

git config core.hooksPath $EISEN_ROOT/.githooks