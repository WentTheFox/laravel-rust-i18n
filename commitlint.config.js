// Conventional Commits (https://www.conventionalcommits.org). release-please reads these messages from main to decide the
// next version and write the changelog, so the subject has to be a readable sentence:
//   feat: add Welsh plural mapping   (minor)      fix(convert): keep tag order   (patch)      feat!: rename Translator::load   (breaking)
module.exports = {
    extends: ['@commitlint/config-conventional'],
    rules: {
        'header-max-length': [2, 'always', 100],
        // URLs and pasted output in a body are allowed to run long
        'body-max-line-length': [1, 'always', 100],
        'footer-max-line-length': [1, 'always', 100],
    },
};
