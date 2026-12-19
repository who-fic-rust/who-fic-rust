.PHONY: ci-minimum-supported-rust-version

# Check and test on Rust N-2 (the MSRV) and N-1; see bin/make-ci-minimum-supported-rust-version.
ci-minimum-supported-rust-version:
	bin/make-ci-minimum-supported-rust-version

.PHONY: test-benchmarks
test-benchmarks:
	bin/test-benchmarks

.PHONY: test-coverage
test-coverage:
	bin/test-coverage

.PHONY: smoke
smoke:
	bin/ci-local --smoke

.PHONY: test-changed
test-changed:
	bin/ci-local --changed

.PHONY: ci-fast
ci-fast:
	bin/ci-local --fast

.PHONY: test-ci-local
test-ci-local:
	bin/test-ci-local

.PHONY: install-hooks
install-hooks:
	bin/install-hooks
