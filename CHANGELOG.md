# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [7.1.3] - 2026-12-14

### Changed

- Updated pip from 26.3 to 26.3.1. ([#672](https://github.com/heroku/buildpacks-python/pull/672))
- Updated Poetry from 2.5.2 to 2.5.3. ([#672](https://github.com/heroku/buildpacks-python/pull/672))
- Updated uv from 0.13.11 to 0.13.15. ([#672](https://github.com/heroku/buildpacks-python/pull/672))

## [7.1.2] - 2026-12-08

### Changed

- The Python 3.15 version alias now resolves to Python 3.15.3. ([#670](https://github.com/heroku/buildpacks-python/pull/670))
- The Python 3.14 version alias now resolves to Python 3.14.11. ([#670](https://github.com/heroku/buildpacks-python/pull/670))

## [7.1.1] - 2026-12-01

### Changed

- Updated Poetry from 2.5.1 to 2.5.2. ([#667](https://github.com/heroku/buildpacks-python/pull/667))
- Updated uv from 0.13.9 to 0.13.11. ([#667](https://github.com/heroku/buildpacks-python/pull/667))

## [7.1.0] - 2026-11-19

### Changed

- Updated libcnb to 0.32.2, which fixes OpenTelemetry events emitted during error handling being dropped. ([#662](https://github.com/heroku/buildpacks-python/pull/662))
- Updated pip from 26.2.2 to 26.3. ([#663](https://github.com/heroku/buildpacks-python/pull/663))
- Updated uv from 0.13.6 to 0.13.9. ([#663](https://github.com/heroku/buildpacks-python/pull/663))

## [7.0.0] - 2026-11-09

### Changed

- Updated the default Python version from 3.14 to 3.15. ([#658](https://github.com/heroku/buildpacks-python/pull/658))

## [6.10.1] - 2026-11-02

### Changed

- Updated uv from 0.13.4 to 0.13.6. ([#654](https://github.com/heroku/buildpacks-python/pull/654))

## [6.10.0] - 2026-10-26

### Changed

- Deprecated support for Python 3.11. ([#651](https://github.com/heroku/buildpacks-python/pull/651))
- Updated the Python 3.10 deprecation warning to reflect that it has now reached upstream end-of-life. ([#650](https://github.com/heroku/buildpacks-python/pull/650))

## [6.9.3] - 2026-10-26

### Changed

- The Python 3.15 version alias now resolves to Python 3.15.2. ([#648](https://github.com/heroku/buildpacks-python/pull/648))
- The Python 3.14 version alias now resolves to Python 3.14.10. ([#648](https://github.com/heroku/buildpacks-python/pull/648))
- The Python 3.13 version alias now resolves to Python 3.13.18. ([#648](https://github.com/heroku/buildpacks-python/pull/648))
- The Python 3.12 version alias now resolves to Python 3.12.16. ([#648](https://github.com/heroku/buildpacks-python/pull/648))
- The Python 3.11 version alias now resolves to Python 3.11.18. ([#648](https://github.com/heroku/buildpacks-python/pull/648))

## [6.9.2] - 2026-10-21

### Changed

- The Python 3.15 version alias now resolves to Python 3.15.1. ([#643](https://github.com/heroku/buildpacks-python/pull/643))
- The Python 3.14 version alias now resolves to Python 3.14.9. ([#643](https://github.com/heroku/buildpacks-python/pull/643))
- The Python 3.13 version alias now resolves to Python 3.13.17. ([#643](https://github.com/heroku/buildpacks-python/pull/643))

## [6.9.1] - 2026-10-21

### Changed

- Updated pip from 26.2.1 to 26.2.2. ([#641](https://github.com/heroku/buildpacks-python/pull/641))
- Updated uv from 0.13.1 to 0.13.4. ([#641](https://github.com/heroku/buildpacks-python/pull/641))

## [6.9.0] - 2026-10-14

### Changed

- Updated uv from 0.12.21 to 0.13.1. ([#635](https://github.com/heroku/buildpacks-python/pull/635))

## [6.8.0] - 2026-10-09

### Added

- Added support for Python 3.15. ([#633](https://github.com/heroku/buildpacks-python/pull/633))

### Changed

- Updated libcnb to 0.32.0, which includes OpenTelemetry crate upgrades. ([#629](https://github.com/heroku/buildpacks-python/pull/629))

### Fixed

- Restored SIMD-accelerated decompression of the uv download. ([#628](https://github.com/heroku/buildpacks-python/pull/628))

## [6.7.0] - 2026-10-02

### Changed

- Updated Poetry from 2.4.2 to 2.5.1. ([#620](https://github.com/heroku/buildpacks-python/pull/620))
- Updated uv from 0.12.9 to 0.12.21. ([#620](https://github.com/heroku/buildpacks-python/pull/620))

## [6.6.2] - 2026-10-01

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.8. ([#619](https://github.com/heroku/buildpacks-python/pull/619))
- The Python 3.13 version alias now resolves to Python 3.13.16. ([#619](https://github.com/heroku/buildpacks-python/pull/619))
- The Python 3.12 version alias now resolves to Python 3.12.15. ([#619](https://github.com/heroku/buildpacks-python/pull/619))
- The Python 3.11 version alias now resolves to Python 3.11.17. ([#619](https://github.com/heroku/buildpacks-python/pull/619))
- The Python 3.10 version alias now resolves to Python 3.10.22. ([#619](https://github.com/heroku/buildpacks-python/pull/619))

## [6.6.1] - 2026-09-03

### Changed

- Updated Poetry from 2.4.1 to 2.4.2. ([#613](https://github.com/heroku/buildpacks-python/pull/613))
- Updated uv from 0.12.5 to 0.12.9. ([#613](https://github.com/heroku/buildpacks-python/pull/613))

## [6.6.0] - 2026-08-18

### Changed

- Updated pip from 26.1.2 to 26.2.1. ([#603](https://github.com/heroku/buildpacks-python/pull/603))
- Updated uv from 0.11.33 to 0.12.5. ([#603](https://github.com/heroku/buildpacks-python/pull/603))

## [6.5.7] - 2026-08-13

### Changed

- The Python 3.12 version alias now resolves to Python 3.12.14. ([#608](https://github.com/heroku/buildpacks-python/pull/608))
- The Python 3.11 version alias now resolves to Python 3.11.16. ([#608](https://github.com/heroku/buildpacks-python/pull/608))
- The Python 3.10 version alias now resolves to Python 3.10.21. ([#608](https://github.com/heroku/buildpacks-python/pull/608))

## [6.5.6] - 2026-08-05

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.7. ([#604](https://github.com/heroku/buildpacks-python/pull/604))
- The Python 3.13 version alias now resolves to Python 3.13.15. ([#604](https://github.com/heroku/buildpacks-python/pull/604))

## [6.5.5] - 2026-07-30

### Changed

- Updated uv from 0.11.28 to 0.11.33. ([#598](https://github.com/heroku/buildpacks-python/pull/598))

## [6.5.4] - 2026-07-10

### Changed

- Updated uv from 0.11.19 to 0.11.28. ([#589](https://github.com/heroku/buildpacks-python/pull/589))

## [6.5.3] - 2026-06-10

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.6. ([#578](https://github.com/heroku/buildpacks-python/pull/578))
- The Python 3.13 version alias now resolves to Python 3.13.14. ([#578](https://github.com/heroku/buildpacks-python/pull/578))

## [6.5.2] - 2026-06-04

### Changed

- Updated pip from 26.1.1 to 26.1.2. ([#576](https://github.com/heroku/buildpacks-python/pull/576))
- Updated Poetry from 2.4.0 to 2.4.1. ([#576](https://github.com/heroku/buildpacks-python/pull/576))
- Updated uv from 0.11.11 to 0.11.19. ([#576](https://github.com/heroku/buildpacks-python/pull/576))

## [6.5.1] - 2026-05-11

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.5. ([#569](https://github.com/heroku/buildpacks-python/pull/569))

## [6.5.0] - 2026-05-07

### Changed

- Updated pip from 26.0.1 to 26.1.1. ([#563](https://github.com/heroku/buildpacks-python/pull/563))
- Updated Poetry from 2.3.4 to 2.4.0. ([#564](https://github.com/heroku/buildpacks-python/pull/564))
- Updated uv from 0.11.6 to 0.11.11. ([#562](https://github.com/heroku/buildpacks-python/pull/562))
- The forbidden env vars check now also rejects `POETRY_VIRTUALENVS_IN_PROJECT`. ([#566](https://github.com/heroku/buildpacks-python/pull/566))
- Updated the wording of the message shown when buildpack detection fails to also mention `uv.lock`. ([#567](https://github.com/heroku/buildpacks-python/pull/567))

## [6.4.1] - 2026-04-13

### Changed

- Updated Poetry from 2.3.3 to 2.3.4. ([#553](https://github.com/heroku/buildpacks-python/pull/553))
- Updated uv from 0.11.3 to 0.11.6. ([#552](https://github.com/heroku/buildpacks-python/pull/552))

## [6.4.0] - 2026-04-09

### Added

- Added support for Ubuntu 26.04 (and thus Heroku-26 / `heroku/builder:26`). ([#550](https://github.com/heroku/buildpacks-python/pull/550))

## [6.3.0] - 2026-04-07

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.4. ([#548](https://github.com/heroku/buildpacks-python/pull/548))
- The Python 3.13 version alias now resolves to Python 3.13.13. ([#548](https://github.com/heroku/buildpacks-python/pull/548))
- The forbidden env vars check now reports all forbidden env vars found rather than only the first. ([#542](https://github.com/heroku/buildpacks-python/pull/542))
- The forbidden env vars check now checks for known problematic Poetry env vars too. ([#542](https://github.com/heroku/buildpacks-python/pull/542))

## [6.2.0] - 2026-04-02

### Changed

- Updated Poetry from 2.3.2 to 2.3.3. ([#532](https://github.com/heroku/buildpacks-python/pull/532))
- Updated uv from 0.10.9 to 0.11.3. ([#535](https://github.com/heroku/buildpacks-python/pull/535))

## [6.1.0] - 2026-03-13

### Changed

- Updated uv from 0.10.7 to 0.10.9. ([#523](https://github.com/heroku/buildpacks-python/pull/523))
- Switched to downloading uv from `releases.astral.sh` instead of GitHub releases. ([#524](https://github.com/heroku/buildpacks-python/pull/524))

## [6.0.1] - 2026-03-03

### Changed

- The Python 3.12 version alias now resolves to Python 3.12.13. ([#521](https://github.com/heroku/buildpacks-python/pull/521))
- The Python 3.11 version alias now resolves to Python 3.11.15. ([#521](https://github.com/heroku/buildpacks-python/pull/521))
- The Python 3.10 version alias now resolves to Python 3.10.20. ([#521](https://github.com/heroku/buildpacks-python/pull/521))

## [6.0.0] - 2026-03-03

### Changed

- Updated pip from 25.3 to 26.0.1. ([#508](https://github.com/heroku/buildpacks-python/pull/508))
- Updated uv from 0.10.1 to 0.10.7. ([#518](https://github.com/heroku/buildpacks-python/pull/518))
- Explicitly configured uv to use hard links to maintain the behaviour of previous versions. ([#519](https://github.com/heroku/buildpacks-python/pull/519))

## [5.1.0] - 2026-02-26

### Changed

- Changed the S3 URL used to download Python to use AWS' dual-stack (IPv6 compatible) endpoint. ([#513](https://github.com/heroku/buildpacks-python/pull/513))

## [5.0.0] - 2026-02-10

### Changed

- Updated uv from 0.9.29 to 0.10.1. ([#510](https://github.com/heroku/buildpacks-python/pull/510))

## [4.1.2] - 2026-02-04

### Changed

- Updated Poetry from 2.3.1 to 2.3.2. ([#501](https://github.com/heroku/buildpacks-python/pull/501))
- Updated uv from 0.9.26 to 0.9.29. ([#506](https://github.com/heroku/buildpacks-python/pull/506))

## [4.1.1] - 2026-02-04

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.3. ([#503](https://github.com/heroku/buildpacks-python/pull/503))
- The Python 3.13 version alias now resolves to Python 3.13.12. ([#503](https://github.com/heroku/buildpacks-python/pull/503))

## [4.1.0] - 2026-01-26

### Changed

- Updated Poetry from 2.2.1 to 2.3.1. ([#495](https://github.com/heroku/buildpacks-python/pull/495))
- Updated uv from 0.9.24 to 0.9.26. ([#492](https://github.com/heroku/buildpacks-python/pull/492))

## [4.0.1] - 2026-01-11

### Changed

- Updated uv from 0.9.21 to 0.9.24. ([#490](https://github.com/heroku/buildpacks-python/pull/490))

## [4.0.0] - 2026-01-07

### Removed

- Removed support for Python 3.9. ([#488](https://github.com/heroku/buildpacks-python/pull/488))

### Changed

- Updated pip from 25.2 to 25.3. ([#453](https://github.com/heroku/buildpacks-python/pull/453))

## [3.0.2] - 2026-01-05

### Changed

- Updated uv from 0.9.17 to 0.9.21. ([#486](https://github.com/heroku/buildpacks-python/pull/486))

## [3.0.1] - 2025-12-10

### Changed

- Updated uv from 0.9.14 to 0.9.17. ([#482](https://github.com/heroku/buildpacks-python/pull/482))

## [3.0.0] - 2025-12-05

### Changed

- Updated the default Python version from 3.13 to 3.14. ([#478](https://github.com/heroku/buildpacks-python/pull/478))
- The Python 3.14 version alias now resolves to Python 3.14.2. ([#479](https://github.com/heroku/buildpacks-python/pull/479))
- The Python 3.13 version alias now resolves to Python 3.13.11. ([#479](https://github.com/heroku/buildpacks-python/pull/479))

## [2.8.1] - 2025-12-02

### Changed

- The Python 3.14 version alias now resolves to Python 3.14.1. ([#476](https://github.com/heroku/buildpacks-python/pull/476))
- The Python 3.13 version alias now resolves to Python 3.13.10. ([#476](https://github.com/heroku/buildpacks-python/pull/476))
- Updated uv from 0.9.11 to 0.9.14. ([#474](https://github.com/heroku/buildpacks-python/pull/474))

## [2.8.0] - 2025-11-21

### Changed

- Deprecated support for Python 3.10. ([#467](https://github.com/heroku/buildpacks-python/pull/467))
- Updated uv from 0.9.9 to 0.9.11. ([#468](https://github.com/heroku/buildpacks-python/pull/468))
- Explicitly disabled pip version checks when bootstrapping pip. ([#470](https://github.com/heroku/buildpacks-python/pull/470))
- Unpinned Poetry's `dulwich` version, since the upstream incompatibility with older Python has been fixed. ([#464](https://github.com/heroku/buildpacks-python/pull/464))

## [2.7.4] - 2025-11-14

### Changed

- Updated uv from 0.9.7 to 0.9.9. ([#461](https://github.com/heroku/buildpacks-python/pull/461))

## [2.7.3] - 2025-11-03

### Changed

- The Python 3.9 version alias now resolves to Python 3.9.25. ([#458](https://github.com/heroku/buildpacks-python/pull/458))
- Updated uv from 0.9.5 to 0.9.7. ([#455](https://github.com/heroku/buildpacks-python/pull/455))

## [2.7.2] - 2025-10-22

### Changed

- Updated uv from 0.8.23 to 0.9.5. ([#446](https://github.com/heroku/buildpacks-python/pull/446) and [#449](https://github.com/heroku/buildpacks-python/pull/449))

### Fixed

- Pinned `dulwich` version when using Poetry to work around an incompatibility with Python <3.9.2. ([#447](https://github.com/heroku/buildpacks-python/pull/447))

## [2.7.1] - 2025-10-15

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.9. ([#444](https://github.com/heroku/buildpacks-python/pull/444))

## [2.7.0] - 2025-10-09

### Added

- Added support for Python 3.14. ([#439](https://github.com/heroku/buildpacks-python/pull/439))

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.8. ([#440](https://github.com/heroku/buildpacks-python/pull/440))
- The Python 3.12 version alias now resolves to Python 3.12.12. ([#441](https://github.com/heroku/buildpacks-python/pull/441))
- The Python 3.11 version alias now resolves to Python 3.11.14. ([#441](https://github.com/heroku/buildpacks-python/pull/441))
- The Python 3.10 version alias now resolves to Python 3.10.19. ([#441](https://github.com/heroku/buildpacks-python/pull/441))
- The Python 3.9 version alias now resolves to Python 3.9.24. ([#441](https://github.com/heroku/buildpacks-python/pull/441))

## [2.6.0] - 2025-10-05

### Changed

- Changed the `pip install` commands used to install the pip and Poetry package managers to now use `--isolated` mode. ([#434](https://github.com/heroku/buildpacks-python/pull/434))
- Added more Python project related file and directory names to the list recognised by buildpack detection. ([#435](https://github.com/heroku/buildpacks-python/pull/435))
- Updated uv from 0.8.20 to 0.8.23. ([#431](https://github.com/heroku/buildpacks-python/pull/431) and [#436](https://github.com/heroku/buildpacks-python/pull/436))

## [2.5.1] - 2025-09-23

### Changed

- Updated Poetry from 2.2.0 to 2.2.1. ([#427](https://github.com/heroku/buildpacks-python/pull/427))
- Updated uv from 0.8.18 to 0.8.20. ([#429](https://github.com/heroku/buildpacks-python/pull/429))

## [2.5.0] - 2025-09-19

### Changed

- Updated Poetry from 2.1.4 to 2.2.0. ([#424](https://github.com/heroku/buildpacks-python/pull/424))
- Updated uv from 0.8.15 to 0.8.18. ([#423](https://github.com/heroku/buildpacks-python/pull/423) and [#425](https://github.com/heroku/buildpacks-python/pull/425))

## [2.4.5] - 2025-09-09

### Changed

- Updated uv from 0.8.13 to 0.8.15. ([#420](https://github.com/heroku/buildpacks-python/pull/420))

## [2.4.4] - 2025-08-26

### Changed

- Updated uv from 0.8.9 to 0.8.13. ([#413](https://github.com/heroku/buildpacks-python/pull/413))

## [2.4.3] - 2025-08-15

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.7. ([#409](https://github.com/heroku/buildpacks-python/pull/409))

## [2.4.2] - 2025-08-13

### Changed

- Updated uv from 0.8.5 to 0.8.9. ([#405](https://github.com/heroku/buildpacks-python/pull/405))

## [2.4.1] - 2025-08-06

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.6. ([#401](https://github.com/heroku/buildpacks-python/pull/401))

## [2.4.0] - 2025-08-06

### Changed

- Updated pip from 25.1.1 to 25.2. ([#394](https://github.com/heroku/buildpacks-python/pull/394))
- Updated Poetry from 2.1.3 to 2.1.4. ([#398](https://github.com/heroku/buildpacks-python/pull/398))
- Updated uv from 0.8.4 to 0.8.5. ([#399](https://github.com/heroku/buildpacks-python/pull/399))

## [2.3.0] - 2025-08-01

### Changed

- Updated uv from 0.7.20 to 0.8.4. ([#393](https://github.com/heroku/buildpacks-python/pull/393))

## [2.2.3] - 2025-07-10

### Changed

- Updated uv from 0.7.13 to 0.7.20. ([#388](https://github.com/heroku/buildpacks-python/pull/388) and [#389](https://github.com/heroku/buildpacks-python/pull/389))

## [2.2.2] - 2025-06-17

### Changed

- Updated uv from 0.7.10 to 0.7.13. ([#380](https://github.com/heroku/buildpacks-python/pull/380))

## [2.2.1] - 2025-06-12

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.5. ([#378](https://github.com/heroku/buildpacks-python/pull/378))

## [2.2.0] - 2025-06-03

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.4. ([#374](https://github.com/heroku/buildpacks-python/pull/374))
- The Python 3.12 version alias now resolves to Python 3.12.11. ([#374](https://github.com/heroku/buildpacks-python/pull/374))
- The Python 3.11 version alias now resolves to Python 3.11.13. ([#374](https://github.com/heroku/buildpacks-python/pull/374))
- The Python 3.10 version alias now resolves to Python 3.10.18. ([#374](https://github.com/heroku/buildpacks-python/pull/374))
- The Python 3.9 version alias now resolves to Python 3.9.23. ([#374](https://github.com/heroku/buildpacks-python/pull/374))
- Updated uv from 0.7.6 to 0.7.10. ([#375](https://github.com/heroku/buildpacks-python/pull/375))

## [2.1.0] - 2025-05-20

### Changed

- Updated pip from 25.0.1 to 25.1.1. ([#365](https://github.com/heroku/buildpacks-python/pull/365))
- Updated Poetry from 2.1.2 to 2.1.3. ([#364](https://github.com/heroku/buildpacks-python/pull/364))
- Updated uv from 0.7.3 to 0.7.6. ([#368](https://github.com/heroku/buildpacks-python/pull/368) and [#369](https://github.com/heroku/buildpacks-python/pull/369))

## [2.0.0] - 2025-05-13

### Added

- Added support for the package manager uv. ([#362](https://github.com/heroku/buildpacks-python/pull/362))

## [1.0.0] - 2025-05-02

### Removed

- Removed support for the deprecated `runtime.txt` file. Python versions must now be specified using a `.python-version` file instead. ([#352](https://github.com/heroku/buildpacks-python/pull/352))
- Removed support for Ubuntu 20.04 (and thus Heroku-20 / `heroku/builder:20`). ([#358](https://github.com/heroku/buildpacks-python/pull/358))

### Changed

- Improved the error messages shown when `.python-version` contains an invalid Python version or stray invisible characters (such as ASCII control codes). ([#353](https://github.com/heroku/buildpacks-python/pull/353) and [#354](https://github.com/heroku/buildpacks-python/pull/354))
- Improved the error messages shown if I/O errors occur. ([#355](https://github.com/heroku/buildpacks-python/pull/355) and [#356](https://github.com/heroku/buildpacks-python/pull/356))

## [0.26.1] - 2025-04-08

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.3. ([#349](https://github.com/heroku/buildpacks-python/pull/349))
- The Python 3.12 version alias now resolves to Python 3.12.10. ([#349](https://github.com/heroku/buildpacks-python/pull/349))
- The Python 3.11 version alias now resolves to Python 3.11.12. ([#349](https://github.com/heroku/buildpacks-python/pull/349))
- The Python 3.10 version alias now resolves to Python 3.10.17. ([#349](https://github.com/heroku/buildpacks-python/pull/349))
- The Python 3.9 version alias now resolves to Python 3.9.22. ([#349](https://github.com/heroku/buildpacks-python/pull/349))

## [0.26.0] - 2025-04-08

### Changed

- Updated pip from 24.3.1 to 25.0.1. ([#332](https://github.com/heroku/buildpacks-python/pull/332))
- Updated Poetry from 2.1.1 to 2.1.2. ([#343](https://github.com/heroku/buildpacks-python/pull/343))
- Updated libcnb to 0.28.1, which includes tracing improvements/fixes. ([#344](https://github.com/heroku/buildpacks-python/pull/344))

## [0.25.0] - 2025-03-11

### Changed

- Stopped using `--link` when running Django's collectstatic command, since it doesn't work with remote storage backends. ([#339](https://github.com/heroku/buildpacks-python/pull/339))

## [0.24.2] - 2025-03-03

### Changed

- Updated libcnb to 0.27.0, which includes opentelemetry 0.28 and the new custom OTLP File Exporter. ([#334](https://github.com/heroku/buildpacks-python/pull/334))

## [0.24.1] - 2025-02-26

### Changed

- Updated Poetry from 2.0.1 to 2.1.1. ([#331](https://github.com/heroku/buildpacks-python/pull/331))

## [0.24.0] - 2025-02-05

### Added

- Added `runtime.txt` support for the `python-3.X` major Python version form. ([#322](https://github.com/heroku/buildpacks-python/pull/322))
- Enabled `libcnb`'s `trace` feature. ([#320](https://github.com/heroku/buildpacks-python/pull/320))

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.2. ([#326](https://github.com/heroku/buildpacks-python/pull/326))
- The Python 3.12 version alias now resolves to Python 3.12.9. ([#326](https://github.com/heroku/buildpacks-python/pull/326))
- Deprecated support for the `runtime.txt` file. ([#325](https://github.com/heroku/buildpacks-python/pull/325))
- Improved the error messages shown when the `.python-version` file contents aren't valid. ([#325](https://github.com/heroku/buildpacks-python/pull/325))

## [0.23.0] - 2025-01-13

### Changed

- Updated Poetry from 1.8.5 to 2.0.1. ([#316](https://github.com/heroku/buildpacks-python/pull/316))

## [0.22.0] - 2025-01-08

### Removed

- Removed support for Python 3.8. ([#313](https://github.com/heroku/buildpacks-python/pull/313))

### Changed

- Deprecated support for Python 3.9. ([#314](https://github.com/heroku/buildpacks-python/pull/314))
- Buildpack detection now recognises more Python-related file and directory names. ([#312](https://github.com/heroku/buildpacks-python/pull/312))
- Improved the error messages shown for EOL or unrecognised major Python versions. ([#313](https://github.com/heroku/buildpacks-python/pull/313))

## [0.21.0] - 2024-12-18

### Changed

- The build now fails early if known problematic Python and pip-related env vars have been set by the user or earlier buildpacks. ([#308](https://github.com/heroku/buildpacks-python/pull/308))
- The `PIP_PYTHON` env var is now only set at build time. ([#307](https://github.com/heroku/buildpacks-python/pull/307))

### Removed

- Stopped setting the `LANG` env var. ([#306](https://github.com/heroku/buildpacks-python/pull/306))
- Stopped setting the `PYTHONHOME` env var. ([#309](https://github.com/heroku/buildpacks-python/pull/309))

## [0.20.1] - 2024-12-13

### Fixed

- Fixed colour resetting for build output header, error and warning messages. ([#303](https://github.com/heroku/buildpacks-python/pull/303) / [heroku/libcnb.rs#890](https://github.com/heroku/libcnb.rs/pull/890))

## [0.20.0] - 2024-12-10

### Changed

- Updated the default Python version from 3.12 to 3.13. ([#299](https://github.com/heroku/buildpacks-python/pull/299))
- Updated Poetry from 1.8.4 to 1.8.5. ([#300](https://github.com/heroku/buildpacks-python/pull/300))

## [0.19.2] - 2024-12-04

### Changed

- The Python 3.13 version alias now resolves to Python 3.13.1. ([#297](https://github.com/heroku/buildpacks-python/pull/297))
- The Python 3.12 version alias now resolves to Python 3.12.8. ([#297](https://github.com/heroku/buildpacks-python/pull/297))
- The Python 3.11 version alias now resolves to Python 3.11.11. ([#297](https://github.com/heroku/buildpacks-python/pull/297))
- The Python 3.10 version alias now resolves to Python 3.10.16. ([#297](https://github.com/heroku/buildpacks-python/pull/297))
- The Python 3.9 version alias now resolves to Python 3.9.21. ([#297](https://github.com/heroku/buildpacks-python/pull/297))

## [0.19.1] - 2024-11-04

### Changed

- Updated pip from 24.2 to 24.3.1. ([#285](https://github.com/heroku/buildpacks-python/pull/285))
- Updated Poetry from 1.8.3 to 1.8.4. ([#286](https://github.com/heroku/buildpacks-python/pull/286))

## [0.19.0] - 2024-10-10

### Added

- Added support for Python 3.13. ([#280](https://github.com/heroku/buildpacks-python/pull/280))

## [0.18.1] - 2024-10-01

### Changed

- The Python 3.12 version alias now resolves to Python 3.12.7. ([#276](https://github.com/heroku/buildpacks-python/pull/276))

## [0.18.0] - 2024-09-17

### Added

- The Python version can now be configured using a `.python-version` file. Both the `3.X` and `3.X.Y` version forms are supported. ([#272](https://github.com/heroku/buildpacks-python/pull/272))

### Changed

- pip is now only available during the build, and is no longer included in the final app image. ([#264](https://github.com/heroku/buildpacks-python/pull/264))
- Improved the error messages shown when an end-of-life or unknown Python version is requested. ([#272](https://github.com/heroku/buildpacks-python/pull/272))

## [0.17.1] - 2024-09-07

### Changed

- Updated the default Python version from 3.12.5 to 3.12.6. ([#266](https://github.com/heroku/buildpacks-python/pull/266))

## [0.17.0] - 2024-09-04

### Added

- Added initial support for the Poetry package manager. ([#261](https://github.com/heroku/buildpacks-python/pull/261))

## [0.16.0] - 2024-08-30

### Changed

- App dependencies are now installed into a virtual environment instead of user site-packages. ([#257](https://github.com/heroku/buildpacks-python/pull/257))
- pip is now installed into its own layer (as a user site-packages install) instead of into system site-packages in the Python layer. ([#258](https://github.com/heroku/buildpacks-python/pull/258))

## [0.15.0] - 2024-08-07

### Changed

- Updated the default Python version from 3.12.4 to 3.12.5. ([#244](https://github.com/heroku/buildpacks-python/pull/244))
- Updated pip from 24.1.2 to 24.2. ([#236](https://github.com/heroku/buildpacks-python/pull/236))

## [0.14.0] - 2024-08-07

### Removed

- Stopped explicitly installing setuptools and wheel. They will be automatically installed by pip into an isolated build environment if they are required for building a package. ([#243](https://github.com/heroku/buildpacks-python/pull/243))

## [0.13.0] - 2024-08-01

### Changed

- Stopped manually creating a `src` directory inside the pip dependencies layer. pip will create the directory itself if needed (when there are editable VCS dependencies). ([#228](https://github.com/heroku/buildpacks-python/pull/228))
- Stopped setting `CPATH` and `PKG_CONFIG_PATH` at launch time. ([#231](https://github.com/heroku/buildpacks-python/pull/231))
- The `bin` directory in the pip dependencies layer is now always added to `PATH` instead of only when an installed dependency has an entry point script. ([#232](https://github.com/heroku/buildpacks-python/pull/232))
- The pip cache layer is now exposed to pip invocations in later buildpacks. ([#234](https://github.com/heroku/buildpacks-python/pull/234))

## [0.12.1] - 2024-07-15

### Changed

- Updated pip from 24.1.1 to 24.1.2. ([#225](https://github.com/heroku/buildpacks-python/pull/225))
- Updated setuptools from 70.1.1 to 70.3.0. ([#224](https://github.com/heroku/buildpacks-python/pull/224))

## [0.12.0] - 2024-06-27

### Changed

- Updated pip from 24.0 to 24.1.1. ([#219](https://github.com/heroku/buildpacks-python/pull/219))
- Updated setuptools from 70.0.0 to 70.1.1. ([#218](https://github.com/heroku/buildpacks-python/pull/218))
- Buildpack detection now recognises more types of Python-related files. ([#215](https://github.com/heroku/buildpacks-python/pull/215))

## [0.11.0] - 2024-06-07

### Changed

- Updated the default Python version from 3.12.3 to 3.12.4. ([#210](https://github.com/heroku/buildpacks-python/pull/210))
- Updated setuptools from 69.5.1 to 70.0.0. ([#205](https://github.com/heroku/buildpacks-python/pull/205))

## [0.10.0] - 2024-05-03

### Added

- Added support for Ubuntu 24.04 (and thus Heroku-24 / `heroku/builder:24`). ([#202](https://github.com/heroku/buildpacks-python/pull/202))
- Added support for the ARM64 CPU architecture (Ubuntu 24.04 only). ([#202](https://github.com/heroku/buildpacks-python/pull/202))

## [0.9.0] - 2024-05-03

### Changed

- Updated setuptools from 68.0.0 to 69.5.1. ([#200](https://github.com/heroku/buildpacks-python/pull/200))
- Updated wheel from 0.42.0 to 0.43.0. ([#179](https://github.com/heroku/buildpacks-python/pull/179))
- The buildpack now implements Buildpack API 0.10 instead of 0.9, and so requires `lifecycle` 0.17.x or newer. ([#197](https://github.com/heroku/buildpacks-python/pull/197))
- The buildpack's base image compatibility metadata is now declared using `[[targets]]` instead of `[[stacks]]`. ([#197](https://github.com/heroku/buildpacks-python/pull/197))
- Changed compression format and S3 URL for Python runtime archives. ([#197](https://github.com/heroku/buildpacks-python/pull/197))

### Removed

- Removed support for Python 3.7. ([#197](https://github.com/heroku/buildpacks-python/pull/197))

## [0.8.4] - 2024-04-09

### Changed

- Updated the default Python version from 3.12.2 to 3.12.3. ([#189](https://github.com/heroku/buildpacks-python/pull/189))

## [0.8.3] - 2024-03-25

### Changed

- Updated pip from 23.3.2 to 24.0. ([#172](https://github.com/heroku/buildpacks-python/pull/172))

## [0.8.2] - 2024-02-07

### Changed

- Updated the default Python version from 3.12.1 to 3.12.2. ([#167](https://github.com/heroku/buildpacks-python/pull/167))

## [0.8.1] - 2024-01-11

### Changed

- Updated pip from 23.3.1 to 23.3.2. ([#156](https://github.com/heroku/buildpacks-python/pull/156))

## [0.8.0] - 2023-12-08

### Changed

- Updated the default Python version from 3.11.6 to 3.12.1. ([#152](https://github.com/heroku/buildpacks-python/pull/152) and [#154](https://github.com/heroku/buildpacks-python/pull/154))
- Updated wheel from 0.41.3 to 0.42.0. ([#150](https://github.com/heroku/buildpacks-python/pull/150))

## [0.7.3] - 2023-11-06

### Changed

- Updated wheel from 0.41.2 to 0.41.3. ([#137](https://github.com/heroku/buildpacks-python/pull/137))

## [0.7.2] - 2023-10-24

### Changed

- Updated pip from 23.2.1 to 23.3.1. ([#131](https://github.com/heroku/buildpacks-python/pull/131))
- Updated wheel from 0.41.0 to 0.41.2. ([#100](https://github.com/heroku/buildpacks-python/pull/100))
- Updated buildpack display name and description. ([#135](https://github.com/heroku/buildpacks-python/pull/135))

## [0.7.1] - 2023-10-02

### Changed

- Updated the default Python version from 3.11.5 to 3.11.6. ([#121](https://github.com/heroku/buildpacks-python/pull/121))

## [0.7.0] - 2023-09-19

### Added

- Django's `collectstatic` command is now automatically run for Django apps that use static files. ([#108](https://github.com/heroku/buildpacks-python/pull/108))

## [0.6.0] - 2023-08-25

### Changed

- Updated the default Python version from 3.11.4 to 3.11.5. ([#101](https://github.com/heroku/buildpacks-python/pull/101))

### Removed

- Removed support for Salesforce Functions. ([#83](https://github.com/heroku/buildpacks-python/pull/83))

## [0.5.0] - 2023-07-24

### Changed

- User-provided environment variables are now propagated to subprocesses such as `pip install`. ([#65](https://github.com/heroku/buildpacks-python/pull/65))
- Updated pip from 23.1.2 to 23.2.1. ([#67](https://github.com/heroku/buildpacks-python/pull/67) and [#76](https://github.com/heroku/buildpacks-python/pull/76))
- Updated setuptools from 67.8.0 to 68.0.0. ([#51](https://github.com/heroku/buildpacks-python/pull/51))
- Updated wheel from 0.40.0 to 0.41.0. ([#78](https://github.com/heroku/buildpacks-python/pull/78))

## [0.4.0] - 2023-06-07

### Changed

- Updated the default Python version from 3.11.3 to 3.11.4. ([#45](https://github.com/heroku/buildpacks-python/pull/45))
- Updated setuptools from 67.7.2 to 67.8.0. ([#43](https://github.com/heroku/buildpacks-python/pull/43))
- Updated libcnb from 0.11.5 to 0.12.0. ([#35](https://github.com/heroku/buildpacks-python/pull/35))
- The buildpack now implements Buildpack API 0.9 instead of 0.8, and so requires `lifecycle` 0.15.x or newer. ([#35](https://github.com/heroku/buildpacks-python/pull/35))

## [0.3.0] - 2023-04-27

### Changed

- Updated pip from 23.0.1 to 23.1.2. ([#31](https://github.com/heroku/buildpacks-python/pull/31))
- Updated setuptools from 67.6.1 to 67.7.2. ([#30](https://github.com/heroku/buildpacks-python/pull/30))

## [0.2.0] - 2023-04-11

### Changed

- Updated the default Python version from 3.11.2 to 3.11.3. ([#22](https://github.com/heroku/buildpacks-python/pull/22))
- Updated setuptools from 67.5.0 to 67.6.1. ([#24](https://github.com/heroku/buildpacks-python/pull/24))
- Updated wheel from 0.38.4 to 0.40.0. ([#24](https://github.com/heroku/buildpacks-python/pull/24))

### Fixed

- The `PYTHONHOME` environment variable is now set, to work around uWSGI not handling relocated Python installs correctly. ([#25](https://github.com/heroku/buildpacks-python/pull/25))

## [0.1.0] - 2023-03-06

### Added

- Initial implementation. ([#3](https://github.com/heroku/buildpacks-python/pull/3))

[unreleased]: https://github.com/heroku/buildpacks-python/compare/v7.1.3...HEAD
[7.1.3]: https://github.com/heroku/buildpacks-python/compare/v7.1.2...v7.1.3
[7.1.2]: https://github.com/heroku/buildpacks-python/compare/v7.1.1...v7.1.2
[7.1.1]: https://github.com/heroku/buildpacks-python/compare/v7.1.0...v7.1.1
[7.1.0]: https://github.com/heroku/buildpacks-python/compare/v7.0.0...v7.1.0
[7.0.0]: https://github.com/heroku/buildpacks-python/compare/v6.10.1...v7.0.0
[6.10.1]: https://github.com/heroku/buildpacks-python/compare/v6.10.0...v6.10.1
[6.10.0]: https://github.com/heroku/buildpacks-python/compare/v6.9.3...v6.10.0
[6.9.3]: https://github.com/heroku/buildpacks-python/compare/v6.9.2...v6.9.3
[6.9.2]: https://github.com/heroku/buildpacks-python/compare/v6.9.1...v6.9.2
[6.9.1]: https://github.com/heroku/buildpacks-python/compare/v6.9.0...v6.9.1
[6.9.0]: https://github.com/heroku/buildpacks-python/compare/v6.8.0...v6.9.0
[6.8.0]: https://github.com/heroku/buildpacks-python/compare/v6.7.0...v6.8.0
[6.7.0]: https://github.com/heroku/buildpacks-python/compare/v6.6.2...v6.7.0
[6.6.2]: https://github.com/heroku/buildpacks-python/compare/v6.6.1...v6.6.2
[6.6.1]: https://github.com/heroku/buildpacks-python/compare/v6.6.0...v6.6.1
[6.6.0]: https://github.com/heroku/buildpacks-python/compare/v6.5.7...v6.6.0
[6.5.7]: https://github.com/heroku/buildpacks-python/compare/v6.5.6...v6.5.7
[6.5.6]: https://github.com/heroku/buildpacks-python/compare/v6.5.5...v6.5.6
[6.5.5]: https://github.com/heroku/buildpacks-python/compare/v6.5.4...v6.5.5
[6.5.4]: https://github.com/heroku/buildpacks-python/compare/v6.5.3...v6.5.4
[6.5.3]: https://github.com/heroku/buildpacks-python/compare/v6.5.2...v6.5.3
[6.5.2]: https://github.com/heroku/buildpacks-python/compare/v6.5.1...v6.5.2
[6.5.1]: https://github.com/heroku/buildpacks-python/compare/v6.5.0...v6.5.1
[6.5.0]: https://github.com/heroku/buildpacks-python/compare/v6.4.1...v6.5.0
[6.4.1]: https://github.com/heroku/buildpacks-python/compare/v6.4.0...v6.4.1
[6.4.0]: https://github.com/heroku/buildpacks-python/compare/v6.3.0...v6.4.0
[6.3.0]: https://github.com/heroku/buildpacks-python/compare/v6.2.0...v6.3.0
[6.2.0]: https://github.com/heroku/buildpacks-python/compare/v6.1.0...v6.2.0
[6.1.0]: https://github.com/heroku/buildpacks-python/compare/v6.0.1...v6.1.0
[6.0.1]: https://github.com/heroku/buildpacks-python/compare/v6.0.0...v6.0.1
[6.0.0]: https://github.com/heroku/buildpacks-python/compare/v5.1.0...v6.0.0
[5.1.0]: https://github.com/heroku/buildpacks-python/compare/v5.0.0...v5.1.0
[5.0.0]: https://github.com/heroku/buildpacks-python/compare/v4.1.2...v5.0.0
[4.1.2]: https://github.com/heroku/buildpacks-python/compare/v4.1.1...v4.1.2
[4.1.1]: https://github.com/heroku/buildpacks-python/compare/v4.1.0...v4.1.1
[4.1.0]: https://github.com/heroku/buildpacks-python/compare/v4.0.1...v4.1.0
[4.0.1]: https://github.com/heroku/buildpacks-python/compare/v4.0.0...v4.0.1
[4.0.0]: https://github.com/heroku/buildpacks-python/compare/v3.0.2...v4.0.0
[3.0.2]: https://github.com/heroku/buildpacks-python/compare/v3.0.1...v3.0.2
[3.0.1]: https://github.com/heroku/buildpacks-python/compare/v3.0.0...v3.0.1
[3.0.0]: https://github.com/heroku/buildpacks-python/compare/v2.8.1...v3.0.0
[2.8.1]: https://github.com/heroku/buildpacks-python/compare/v2.8.0...v2.8.1
[2.8.0]: https://github.com/heroku/buildpacks-python/compare/v2.7.4...v2.8.0
[2.7.4]: https://github.com/heroku/buildpacks-python/compare/v2.7.3...v2.7.4
[2.7.3]: https://github.com/heroku/buildpacks-python/compare/v2.7.2...v2.7.3
[2.7.2]: https://github.com/heroku/buildpacks-python/compare/v2.7.1...v2.7.2
[2.7.1]: https://github.com/heroku/buildpacks-python/compare/v2.7.0...v2.7.1
[2.7.0]: https://github.com/heroku/buildpacks-python/compare/v2.6.0...v2.7.0
[2.6.0]: https://github.com/heroku/buildpacks-python/compare/v2.5.1...v2.6.0
[2.5.1]: https://github.com/heroku/buildpacks-python/compare/v2.5.0...v2.5.1
[2.5.0]: https://github.com/heroku/buildpacks-python/compare/v2.4.5...v2.5.0
[2.4.5]: https://github.com/heroku/buildpacks-python/compare/v2.4.4...v2.4.5
[2.4.4]: https://github.com/heroku/buildpacks-python/compare/v2.4.3...v2.4.4
[2.4.3]: https://github.com/heroku/buildpacks-python/compare/v2.4.2...v2.4.3
[2.4.2]: https://github.com/heroku/buildpacks-python/compare/v2.4.1...v2.4.2
[2.4.1]: https://github.com/heroku/buildpacks-python/compare/v2.4.0...v2.4.1
[2.4.0]: https://github.com/heroku/buildpacks-python/compare/v2.3.0...v2.4.0
[2.3.0]: https://github.com/heroku/buildpacks-python/compare/v2.2.3...v2.3.0
[2.2.3]: https://github.com/heroku/buildpacks-python/compare/v2.2.2...v2.2.3
[2.2.2]: https://github.com/heroku/buildpacks-python/compare/v2.2.1...v2.2.2
[2.2.1]: https://github.com/heroku/buildpacks-python/compare/v2.2.0...v2.2.1
[2.2.0]: https://github.com/heroku/buildpacks-python/compare/v2.1.0...v2.2.0
[2.1.0]: https://github.com/heroku/buildpacks-python/compare/v2.0.0...v2.1.0
[2.0.0]: https://github.com/heroku/buildpacks-python/compare/v1.0.0...v2.0.0
[1.0.0]: https://github.com/heroku/buildpacks-python/compare/v0.26.1...v1.0.0
[0.26.1]: https://github.com/heroku/buildpacks-python/compare/v0.26.0...v0.26.1
[0.26.0]: https://github.com/heroku/buildpacks-python/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/heroku/buildpacks-python/compare/v0.24.2...v0.25.0
[0.24.2]: https://github.com/heroku/buildpacks-python/compare/v0.24.1...v0.24.2
[0.24.1]: https://github.com/heroku/buildpacks-python/compare/v0.24.0...v0.24.1
[0.24.0]: https://github.com/heroku/buildpacks-python/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/heroku/buildpacks-python/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/heroku/buildpacks-python/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/heroku/buildpacks-python/compare/v0.20.1...v0.21.0
[0.20.1]: https://github.com/heroku/buildpacks-python/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/heroku/buildpacks-python/compare/v0.19.2...v0.20.0
[0.19.2]: https://github.com/heroku/buildpacks-python/compare/v0.19.1...v0.19.2
[0.19.1]: https://github.com/heroku/buildpacks-python/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/heroku/buildpacks-python/compare/v0.18.1...v0.19.0
[0.18.1]: https://github.com/heroku/buildpacks-python/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/heroku/buildpacks-python/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/heroku/buildpacks-python/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/heroku/buildpacks-python/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/heroku/buildpacks-python/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/heroku/buildpacks-python/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/heroku/buildpacks-python/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/heroku/buildpacks-python/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/heroku/buildpacks-python/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/heroku/buildpacks-python/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/heroku/buildpacks-python/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/heroku/buildpacks-python/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/heroku/buildpacks-python/compare/v0.8.4...v0.9.0
[0.8.4]: https://github.com/heroku/buildpacks-python/compare/v0.8.3...v0.8.4
[0.8.3]: https://github.com/heroku/buildpacks-python/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/heroku/buildpacks-python/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/heroku/buildpacks-python/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/heroku/buildpacks-python/compare/v0.7.3...v0.8.0
[0.7.3]: https://github.com/heroku/buildpacks-python/compare/v0.7.2...v0.7.3
[0.7.2]: https://github.com/heroku/buildpacks-python/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/heroku/buildpacks-python/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/heroku/buildpacks-python/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/heroku/buildpacks-python/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/heroku/buildpacks-python/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/heroku/buildpacks-python/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/heroku/buildpacks-python/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/heroku/buildpacks-python/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/heroku/buildpacks-python/releases/tag/v0.1.0
