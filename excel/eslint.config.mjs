import { createRequire } from 'node:module';
import { join } from 'node:path';
import { homedir } from 'node:os';

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), '.local/share/ricemath-js-tools');
const req = createRequire(join(tools, 'package.json'));
const tseslint = req('typescript-eslint');

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ['tests/*.ts'],
          maximumDefaultProjectFileMatchCount_THIS_WILL_SLOW_DOWN_LINTING: 16,
        },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      'no-warning-comments': 'error',
      '@typescript-eslint/explicit-function-return-type': 'error',
      'max-lines-per-function': ['error', 80],
      complexity: ['error', 20],
    },
  },
);
