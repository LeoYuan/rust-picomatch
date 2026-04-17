use rust_picomatch::*;

mod picomatch_posix {
    use super::*;

    #[test]
    fn should_use_posix_paths_only_by_default() {
        // SKIP: {
        // SKIP: const match = picomatch('a/**');
        // SKIP: assert(match('a/b'));
        // SKIP: assert(!match('a\\b'));
        // SKIP: }
    }

    #[test]
    fn should_still_be_manually_configurable_to_accept_non_posix_paths() {
        // SKIP: {
        // SKIP: const match = picomatch('a/**', { windows: true });
        // SKIP: assert(match('a\\b'));
        // SKIP: assert(match('a/b'));
        // SKIP: }
    }

}

