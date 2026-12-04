# shellcheck shell=sh
# Puts the tcs-xtce package's programs where a login shell finds them.
# The directory is added only if it is not there already, so this file and
# the other TCS packages' can all be sourced, in any order and any number
# of times, without the path growing. The pkg-config files are the
# tcsxtce package's, whose script adds their directory.

case ":${PATH}:" in
*:/opt/tcs/bin:*)
	;;
*)
	PATH="${PATH:+${PATH}:}/opt/tcs/bin"
	;;
esac
export PATH
