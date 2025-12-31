# Default: Show help menu
default:
    @just help

# ============================================================================
# Help Command
# ============================================================================

help:
    @echo ""
    @echo "\033[1;36m======================================\033[0m"
    @echo "\033[1;36m       LazyDomain Commands            \033[0m"
    @echo "\033[1;36m======================================\033[0m"
    @echo ""
    @echo "\033[1;35m  🚀 Most Common Commands:\033[0m"
    @echo "  just \033[0;33mdev\033[0m                     \033[0;32mRun the TUI application\033[0m"
    @echo "  just \033[0;33mcheck\033[0m                   \033[0;32mCheck code without building\033[0m"
    @echo "  just \033[0;33mtest\033[0m                    \033[0;32mRun all tests\033[0m"
    @echo ""
    @echo "\033[1;35m  🔨 Building:\033[0m"
    @echo "  just \033[0;33mbuild\033[0m                   \033[0;32mBuild debug binary\033[0m"
    @echo "  just \033[0;33mbuild-release\033[0m           \033[0;32mBuild release binary\033[0m"
    @echo ""
    @echo "\033[1;35m  ✅ Verification:\033[0m"
    @echo "  just \033[0;33mcheck\033[0m                   \033[0;32mCheck compilation\033[0m"
    @echo "  just \033[0;33mclippy\033[0m                  \033[0;32mRun clippy linter\033[0m"
    @echo "  just \033[0;33mfmt\033[0m                     \033[0;32mFormat code\033[0m"
    @echo ""
    @echo "\033[1;35m  🧪 Testing:\033[0m"
    @echo "  just \033[0;33mtest\033[0m                    \033[0;32mRun all tests\033[0m"
    @echo "  just \033[0;33mtest-unit\033[0m               \033[0;32mRun unit tests\033[0m"
    @echo "  just \033[0;33mtest-integration\033[0m        \033[0;32mRun integration tests\033[0m"
    @echo "  just \033[0;33mtest-rdap\033[0m               \033[0;32mRun RDAP regression tests\033[0m"
    @echo ""
    @echo "\033[1;35m  🛠️  Utilities:\033[0m"
    @echo "  just \033[0;33mclean\033[0m                   \033[0;32mClean build artifacts\033[0m"
    @echo "  just \033[0;33minstall\033[0m                 \033[0;32mInstall binary to PATH\033[0m"
    @echo "  just \033[0;33muninstall\033[0m               \033[0;32mUninstall binary from PATH\033[0m"
    @echo ""
    @echo "\033[1;35m  📦 Release:\033[0m"
    @echo "  just \033[0;33mpub\033[0m                     \033[0;32mBump version, publish to crates.io, and install\033[0m"
    @echo ""
    @echo "\033[1;35m  🎬 Demo Recording:\033[0m"
    @echo "  just \033[0;33mdemo-record\033[0m             \033[0;32mRecord automated demo (VHS)\033[0m"
    @echo "  just \033[0;33mdemo-interactive\033[0m        \033[0;32mRecord manual demo (asciinema)\033[0m"
    @echo "  just \033[0;33mdemo-replay\033[0m             \033[0;32mReplay interactive demo\033[0m"
    @echo "  just \033[0;33mdemo-upload\033[0m             \033[0;32mUpload to asciinema.org\033[0m"
    @echo "  just \033[0;33mdemo-gif\033[0m                \033[0;32mConvert interactive to GIF\033[0m"
    @echo "  just \033[0;33mdemo-clean\033[0m              \033[0;32mRemove all demo files\033[0m"
    @echo ""
    @echo "\033[1;35m  🌐 Namecheap Operations:\033[0m"
    @echo "  just \033[0;33mnamecheap-list\033[0m          \033[0;32mList all domains\033[0m"
    @echo "  just \033[0;33mnamecheap-dns\033[0m <domain>  \033[0;32mGet DNS records for domain\033[0m"
    @echo ""
    @echo "\033[1;35m  🔧 Namecheap Development:\033[0m"
    @echo "  just \033[0;33mnamecheap\033[0m               \033[0;32mRun all namecheap-api checks\033[0m"
    @echo "  just \033[0;33mnamecheap-build\033[0m         \033[0;32mBuild namecheap-api crate\033[0m"
    @echo "  just \033[0;33mnamecheap-test\033[0m          \033[0;32mRun namecheap-api tests\033[0m"
    @echo "  just \033[0;33mnamecheap-check\033[0m         \033[0;32mCheck namecheap-api crate\033[0m"
    @echo "  just \033[0;33mnamecheap-clippy\033[0m        \033[0;32mRun clippy on namecheap-api\033[0m"
    @echo "  just \033[0;33mnamecheap-doc\033[0m           \033[0;32mGenerate namecheap-api docs\033[0m"
    @echo ""

# ============================================================================
# Development Commands
# ============================================================================
import 'justfiles/development/dev.just'

# ============================================================================
# Building Commands
# ============================================================================
import 'justfiles/building/build.just'
import 'justfiles/building/build-release.just'

# ============================================================================
# Verification Commands
# ============================================================================
import 'justfiles/verification/check.just'
import 'justfiles/verification/clippy.just'
import 'justfiles/verification/fmt.just'

# ============================================================================
# Testing Commands
# ============================================================================
import 'justfiles/testing/test.just'
import 'justfiles/testing/test-unit.just'
import 'justfiles/testing/test-integration.just'
import 'justfiles/testing/test-rdap.just'

# ============================================================================
# Utilities Commands
# ============================================================================
import 'justfiles/utilities/clean.just'
import 'justfiles/utilities/install.just'
import 'justfiles/utilities/uninstall.just'
import 'justfiles/utilities/demo.just'

# ============================================================================
# Release Commands
# ============================================================================
import 'justfiles/release/pub.just'

# ============================================================================
# Namecheap API Commands
# ============================================================================
import 'justfiles/namecheap/namecheap.just'
import 'justfiles/namecheap/namecheap-build.just'
import 'justfiles/namecheap/namecheap-build-release.just'
import 'justfiles/namecheap/namecheap-check.just'
import 'justfiles/namecheap/namecheap-clippy.just'
import 'justfiles/namecheap/namecheap-test.just'
import 'justfiles/namecheap/namecheap-doc.just'
import 'justfiles/namecheap/namecheap-list.just'
import 'justfiles/namecheap/namecheap-dns.just'
