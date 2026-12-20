// This file is part of the uutils hostname package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

use uutests::new_ucmd;

#[test]
fn test_invalid_arg() {
    new_ucmd!().arg("--definitely-invalid").fails().code_is(1);
}

#[cfg(unix)]
mod unix {
    use std::process::Command;

    // The binary is run directly: the test helper adds the name of the utility
    // as a first operand, which would be taken for a host name to set.
    fn run(args: &[&str]) -> std::process::Output {
        Command::new(crate::TESTS_BINARY)
            .args(args)
            .output()
            .unwrap()
    }

    fn output_of(args: &[&str]) -> String {
        let output = run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    #[test]
    fn test_last_display_option_wins() {
        // the earlier options are ignored, even those that would need name resolution
        assert_eq!(output_of(&["-f", "-s"]), output_of(&["-s"]));
        assert_eq!(output_of(&["-d", "-f", "-s"]), output_of(&["-s"]));
        assert_eq!(output_of(&["-fs"]), output_of(&["-s"]));
        assert_eq!(output_of(&["-s", "-s"]), output_of(&["-s"]));
    }

    #[test]
    fn test_boot_without_a_name_displays() {
        assert_eq!(output_of(&["-b"]), output_of(&[]));
        assert_eq!(output_of(&["-b", "-s"]), output_of(&["-s"]));
    }

    #[test]
    fn test_all_ip_addresses_end_with_a_space() {
        let out = output_of(&["-I"]);
        assert!(out == "\n" || out.ends_with(" \n"), "{out:?}");
    }

    // Only the parsing is checked: running it would set the host name when the
    // rule is broken and the tests run as root.
    #[test]
    fn test_display_option_with_a_name_is_rejected() {
        for args in [["hostname", "-s", "name"], ["hostname", "name", "-s"]] {
            assert!(hostname::uu_app().try_get_matches_from(args).is_err());
        }
    }

    #[test]
    fn test_all_fqdns_end_with_a_space() {
        let out = output_of(&["-A"]);
        assert!(out == "\n" || out.ends_with(" \n"), "{out:?}");
    }

    #[test]
    fn test_missing_nis_domain_message() {
        let output = run(&["-y"]);
        if !output.status.success() {
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                "hostname: Local domain name not set\n"
            );
        }
    }
}
