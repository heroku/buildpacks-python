use crate::packaging_tool_versions::UV_VERSION;
use crate::python_version::{
    DEFAULT_PYTHON_FULL_VERSION, DEFAULT_PYTHON_VERSION, LATEST_PYTHON_3_13,
};
use crate::tests::default_build_config;
use indoc::{formatdoc, indoc};
use libcnb_test::{
    BuildpackReference, PackResult, TestRunner, assert_contains, assert_contains_match,
    assert_empty,
};
use std::env::consts::ARCH;

#[test]
#[ignore = "integration test"]
fn uv_basic_install_and_cache_reuse() {
    let mut config = default_build_config("tests/fixtures/uv_basic");
    config.buildpacks(vec![
        BuildpackReference::CurrentCrate,
        BuildpackReference::Other("file://tests/fixtures/testing_buildpack".to_string()),
    ]);

    TestRunner::default().build(&config, |context| {
        assert_empty!(context.pack_stderr);
        assert_contains_match!(
            context.pack_stdout,
            &formatdoc! {"
                \\[Determining Python version\\]
                Using Python version {DEFAULT_PYTHON_VERSION} specified in .python-version
                
                \\[Installing Python\\]
                Installing Python {DEFAULT_PYTHON_FULL_VERSION}
                
                \\[Installing uv\\]
                Installing uv {UV_VERSION}
                
                \\[Installing dependencies using uv\\]
                Creating virtual environment
                Running 'uv sync --locked --no-default-groups'
                Resolved .+ packages in .+s
                Prepared 1 package in .+s
                Installed 1 package in .+s
                Bytecode compiled 1 file in .+s
                 \\+ typing-extensions==4.16.0
                
                ## Testing buildpack ##

                Build-time env vars:
                CPATH=/layers/heroku_python/venv/include:/layers/heroku_python/python/include/python3.15:/layers/heroku_python/python/include
                LD_LIBRARY_PATH=/layers/heroku_python/venv/lib:/layers/heroku_python/python/lib
                LIBRARY_PATH=/layers/heroku_python/venv/lib:/layers/heroku_python/python/lib
                PATH=/layers/heroku_python/venv/bin:/layers/heroku_python/uv/bin:/layers/heroku_python/python/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
                PKG_CONFIG_PATH=/layers/heroku_python/python/lib/pkgconfig
                PYTHONUNBUFFERED=1
                SOURCE_DATE_EPOCH=315532801
                UV_CACHE_DIR=/layers/heroku_python/uv-cache
                UV_LINK_MODE=hardlink
                UV_NO_MANAGED_PYTHON=1
                UV_PROJECT_ENVIRONMENT=/layers/heroku_python/venv
                UV_PYTHON_DOWNLOADS=never
                VIRTUAL_ENV=/layers/heroku_python/venv

                Python sys.path:
                \\['',
                 '/layers/heroku_python/python/lib/python315.zip',
                 '/layers/heroku_python/python/lib/python3.15',
                 '/layers/heroku_python/python/lib/python3.15/lib-dynload',
                 '/layers/heroku_python/venv/lib/python3.15/site-packages'\\]

                Package manager version and installed packages:
                uv {UV_VERSION} \\({ARCH}-unknown-linux-gnu\\)
                Using Python {DEFAULT_PYTHON_FULL_VERSION} environment at: /layers/heroku_python/venv
                Package           Version
                ----------------- -------
                typing-extensions 4.16.0

                typing_extensions imported from: /layers/heroku_python/venv/lib/python3.15/site-packages/typing_extensions.py
            "}
        );

        // Check that at launch-time:
        // - The correct env vars are set.
        // - uv isn't available.
        // - Python can find the typing-extensions package.
        let command_output = context.run_shell_command(
            indoc! {r#"
                set -euo pipefail
                echo 'Launch-time env vars:'
                printenv | sort | grep -vE '^(_|HOME|HOSTNAME|OLDPWD|PWD|SHLVL)='
                ! command -v uv > /dev/null || { echo 'uv unexpectedly found!' && exit 1; }
                python -c 'import typing_extensions; print(f"typing_extensions imported from: {typing_extensions.__file__}")'
            "#}
        );
        assert_empty!(command_output.stderr);
        assert_eq!(
            command_output.stdout,
            formatdoc! {"
                Launch-time env vars:
                LD_LIBRARY_PATH=/layers/heroku_python/venv/lib:/layers/heroku_python/python/lib
                PATH=/layers/heroku_python/venv/bin:/layers/heroku_python/python/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
                PYTHONUNBUFFERED=1
                VIRTUAL_ENV=/layers/heroku_python/venv
                typing_extensions imported from: /layers/heroku_python/venv/lib/python3.15/site-packages/typing_extensions.py
            "}
        );

        context.rebuild(&config, |rebuild_context| {
            assert_empty!(rebuild_context.pack_stderr);
            assert_contains_match!(
                rebuild_context.pack_stdout,
                &formatdoc! {"
                    \\[Determining Python version\\]
                    Using Python version {DEFAULT_PYTHON_VERSION} specified in .python-version
                    
                    \\[Installing Python\\]
                    Using cached Python {DEFAULT_PYTHON_FULL_VERSION}
                    
                    \\[Installing uv\\]
                    Using cached uv {UV_VERSION}
                    
                    \\[Installing dependencies using uv\\]
                    Using cached virtual environment
                    Running 'uv sync --locked --no-default-groups'
                    Resolved .+ packages in .+s
                    Bytecode compiled 1 file in .+s
                    
                    ## Testing buildpack ##
                "}
            );
        });
    });
}

#[test]
#[ignore = "integration test"]
fn uv_cache_invalidation_package_manager_changed() {
    let config = default_build_config("tests/fixtures/poetry_basic");
    let rebuild_config = default_build_config("tests/fixtures/uv_basic");

    TestRunner::default().build(config, |context| {
        context.rebuild(rebuild_config, |rebuild_context| {
            assert_empty!(rebuild_context.pack_stderr);
            assert_contains_match!(
                rebuild_context.pack_stdout,
                &formatdoc! {"
                    \\[Determining Python version\\]
                    Using Python version {DEFAULT_PYTHON_VERSION} specified in .python-version
                    
                    \\[Installing Python\\]
                    Using cached Python {DEFAULT_PYTHON_FULL_VERSION}
                    
                    \\[Installing uv\\]
                    Installing uv {UV_VERSION}
                    
                    \\[Installing dependencies using uv\\]
                    Discarding cached virtual environment
                    Creating virtual environment
                    Running 'uv sync --locked --no-default-groups'
                    Resolved .+ packages in .+s
                    Prepared 1 package in .+s
                    Installed 1 package in .+s
                    Bytecode compiled 1 file in .+s
                     \\+ typing-extensions==4.16.0
                "}
            );
        });
    });
}

// This tests that cached layers from a previous buildpack version are compatible, or if we've
// decided to break compatibility recently, that the layers are at least invalidated gracefully.
#[test]
#[ignore = "integration test"]
fn uv_cache_previous_buildpack_version() {
    let mut config = default_build_config("tests/fixtures/uv_basic");
    config.buildpacks([BuildpackReference::Other(
        "docker://docker.io/heroku/buildpack-python:6.8.0".to_string(),
    )]);
    let rebuild_config = default_build_config("tests/fixtures/uv_basic");

    TestRunner::default().build(config, |context| {
        context.rebuild(rebuild_config, |rebuild_context| {
            assert_empty!(rebuild_context.pack_stderr);
            assert_contains_match!(
                rebuild_context.pack_stdout,
                &formatdoc! {"
                    \\[Determining Python version\\]
                    Using Python version {DEFAULT_PYTHON_VERSION} specified in .python-version
                    
                    \\[Installing Python\\]
                    Discarding cached Python 3.15.0 since:
                     - The Python version has changed from 3.15.0 to {DEFAULT_PYTHON_FULL_VERSION}
                    Installing Python {DEFAULT_PYTHON_FULL_VERSION}
                    
                    \\[Installing uv\\]
                    Discarding cached uv 0.12.21
                    Installing uv {UV_VERSION}
                    
                    \\[Installing dependencies using uv\\]
                    Discarding cached virtual environment
                    Creating virtual environment
                    Running 'uv sync --locked --no-default-groups'
                    Resolved .+ packages in .+s
                    Prepared 1 package in .+s
                    Installed 1 package in .+s
                    Bytecode compiled 1 file in .+s
                     \\+ typing-extensions==4.16.0
                "}
            );
        });
    });
}

// This tests that:
//  - Installing the current project in editable mode using the uv_build build backend works.
//  - Git from the base image can be found (i.e. the system PATH has been correctly propagated to uv).
//  - Building/compiling a source distribution package (as opposed to a pre-built wheel) works.
//  - The Python headers can be found in the `include/pythonX.Y/` directory of the Python layer.
//  - At launch-time, the editable project's entrypoint script is on PATH and the VCS package can
//    be imported.
#[test]
#[ignore = "integration test"]
fn uv_editable_git_compiled() {
    let config = default_build_config("tests/fixtures/uv_editable_git_compiled");

    TestRunner::default().build(config, |context| {
        assert_empty!(context.pack_stderr);
        assert_contains_match!(
            context.pack_stdout,
            indoc! {"
                \\[Installing dependencies using uv\\]
                Creating virtual environment
                Running 'uv sync --locked --no-default-groups'
                Resolved 2 packages in .+ms
                   (?s:.)+
                Prepared 2 packages in .+s
                Installed 2 packages in .+s
                Bytecode compiled 0 files in .+s
                 \\+ extension-dist==0.1 \\(from git\\+https://github.com/pypa/wheel.git@7855525de4093257e7bfb434877265e227356566#subdirectory=tests/testdata/extension.dist\\)
                 \\+ uv-editable-git-compiled==0.0.0 \\(from file:///workspace\\)
            "}
        );

        let command_output = context.run_shell_command(indoc! {r#"
            set -euo pipefail
            project-entrypoint
            python -c 'import extension; print(f"extension imported from: {extension.__file__}")'
        "#});
        assert_empty!(command_output.stderr);
        assert_eq!(
            command_output.stdout,
            formatdoc! {"
                project-entrypoint ran from: /workspace/src/uv_editable_git_compiled/__init__.py
                extension imported from: /layers/heroku_python/venv/lib/python3.15/site-packages/extension.cpython-315-{ARCH}-linux-gnu.so
            "}
        );
    });
}

// This checks that our chosen uv version supports our oldest supported Python version.
#[test]
#[ignore = "integration test"]
fn uv_oldest_python() {
    let config = default_build_config("tests/fixtures/uv_oldest_python");

    TestRunner::default().build(config, |context| {
        assert_empty!(context.pack_stderr);
        assert_contains_match!(
            context.pack_stdout,
            &formatdoc! {"
                \\[Determining Python version\\]
                Using Python version 3.10.0 specified in .python-version
                
                \\[Warning: Support for Python 3.10 is deprecated\\]
                Python 3.10 reached its upstream end-of-life on 1st October 2026,
                and so no longer receives security updates:
                https://devguide.python.org/versions/#supported-versions
                
                As such, support for Python 3.10 will be removed from this
                buildpack on 6th January 2027.
                
                Upgrade to a newer Python version as soon as possible, by
                changing the version in your .python-version file.
                
                For more information, see:
                https://devcenter.heroku.com/articles/python-support#supported-python-versions
                
                
                \\[Installing Python\\]
                Installing Python 3.10.0
                
                \\[Installing uv\\]
                Installing uv {UV_VERSION}
                
                \\[Installing dependencies using uv\\]
                Creating virtual environment
                Running 'uv sync --locked --no-default-groups'
                Resolved 2 packages in .+s
                Prepared 1 package in .+s
                Installed 1 package in .+s
                Bytecode compiled 1 file in .+s
                 \\+ typing-extensions==4.16.0
            "}
        );
    });
}

// This tests the error message when there is no .python-version file, and in particular the case where
// the buildpack's default Python version is not compatible with `requires-python` in pyproject.toml.
// (Since we must prevent uv from downloading its own Python or using system Python, and also want a
// clearer error message than using `--python` or `UV_PYTHON` would give us).
#[test]
#[ignore = "integration test"]
fn uv_no_python_version_file() {
    let mut config = default_build_config("tests/fixtures/uv_no_python_version_file");
    config.expected_pack_result(PackResult::Failure);

    TestRunner::default().build(config, |context| {
        assert_contains!(
            context.pack_stdout,
            &formatdoc! {"
                [Determining Python version]

                [Error: No Python version was specified]
                When using the package manager uv on Heroku, you must specify
                your app's Python version with a .python-version file.

                To add a .python-version file:
                
                1. Make sure you are in the root directory of your app
                   and not a subdirectory.
                2. Run 'uv python pin {DEFAULT_PYTHON_VERSION}'
                   (adjust to match your app's major Python version).
                3. Commit the changes to your Git repository using
                   'git add --all' and then 'git commit'.

                We strongly recommend that you don't specify the Python patch
                version number, since it will pin your app to an exact Python
                version and so stop your app from receiving security updates
                each time it builds.


                ERROR: failed to build: exit status 1
            "}
        );
    });
}

// This tests the error message when a runtime.txt is present, and in particular the case where
// the runtime.txt version is not compatible with `requires-python` in pyproject.toml. (Since we
// must prevent uv from downloading its own Python or using system Python, and also want a clearer
// error message than using `--python` or `UV_PYTHON` would give us).
#[test]
#[ignore = "integration test"]
fn uv_runtime_txt() {
    let mut config = default_build_config("tests/fixtures/uv_runtime_txt");
    config.expected_pack_result(PackResult::Failure);

    TestRunner::default().build(config, |context| {
        assert_contains!(
            context.pack_stdout,
            &formatdoc! {"
                [Determining Python version]

                [Error: The runtime.txt file isn't supported]
                The runtime.txt file can no longer be used, since it has been
                replaced by the more widely supported .python-version file.

                Please switch to a .python-version file instead:

                1. Make sure you are in the root directory of your app
                   and not a subdirectory.
                2. Delete your runtime.txt file.
                3. Run 'uv python pin {DEFAULT_PYTHON_VERSION}'
                   (adjust to match your app's major Python version).
                4. Commit the changes to your Git repository using
                   'git add --all' and then 'git commit'.

                We strongly recommend that you don't specify the Python patch
                version number, since it will pin your app to an exact Python
                version and so stop your app from receiving security updates
                each time it builds.


                ERROR: failed to build: exit status 1
            "}
        );
    });
}

// This tests the error message when `requires-python` in pyproject.toml isn't compatible with
// the version in .python-version. This might seem unnecessary since it's testing something uv
// validates itself, however, the quality of the error message here depends on what uv options
// we use (for example, using `--python` or `UV_PYTHON` results in a worse error message).
#[test]
#[ignore = "integration test"]
fn uv_mismatched_python_version() {
    let mut config = default_build_config("tests/fixtures/uv_mismatched_python_version");
    config.expected_pack_result(PackResult::Failure);

    TestRunner::default().build(config, |context| {
        assert_contains!(
            context.pack_stdout,
            &formatdoc! {"
                [Installing dependencies using uv]
                Creating virtual environment
                Running 'uv sync --locked --no-default-groups'
                Using CPython {LATEST_PYTHON_3_13} interpreter at: /layers/heroku_python/python/bin/python3.13
                error: The Python request from `.python-version` resolved to Python {LATEST_PYTHON_3_13}, which is incompatible with the project's Python requirement: `==3.12.*` (from `project.requires-python`)
                Use `uv python pin` to update the `.python-version` file to a compatible version

                [Error: Unable to install dependencies using uv]
                The 'uv sync' command to install the app's
                dependencies failed (exit status: 2).

                See the log output above for more information.

                ERROR: failed to build: exit status 1
            "}
        );
    });
}

#[test]
#[ignore = "integration test"]
fn uv_lockfile_out_of_sync() {
    let mut config = default_build_config("tests/fixtures/uv_lockfile_out_of_sync");
    config.expected_pack_result(PackResult::Failure);

    TestRunner::default().build(config, |context| {
        assert_contains_match!(
            context.pack_stdout,
            indoc! {"
                \\[Installing dependencies using uv\\]
                Creating virtual environment
                Running 'uv sync --locked --no-default-groups'
                Resolved 2 packages in .+s
                error: The lockfile at `uv.lock` needs to be updated, but `--locked` was provided.
                  cause: Requirements for `uv-lockfile-out-of-sync==0.0.0` differ; added: typing-extensions

                hint: To update the lockfile, run `uv lock`.

                \\[Error: Unable to install dependencies using uv\\]
                The 'uv sync' command to install the app's
                dependencies failed \\(exit status: 1\\).

                See the log output above for more information.

                ERROR: failed to build: exit status 1
            "}
        );
    });
}
