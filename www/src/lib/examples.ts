import graphqlInput from '../../../examples/graphql.graphql?raw';
import graphqlGrammar from '../../../examples/graphql.langue?raw';
import iniInput from '../../../examples/ini.ini?raw';
import iniGrammar from '../../../examples/ini.langue?raw';
import jsonInput from '../../../examples/json.json?raw';
import jsonGrammar from '../../../examples/json.langue?raw';
import justInput from '../../../examples/just.just?raw';
import justGrammar from '../../../examples/just.langue?raw';
import langueGrammar from '../../../examples/langue.langue?raw';
import luaGrammar from '../../../examples/lua.langue?raw';
import luaInput from '../../../examples/lua.lua?raw';
import modulesGrammar from '../../../examples/modules.langue?raw';
import modulesInput from '../../../examples/modules.mod?raw';
import nixGrammar from '../../../examples/nix.langue?raw';
import nixInput from '../../../examples/nix.nix?raw';
import pythonGrammar from '../../../examples/python.langue?raw';
import pythonInput from '../../../examples/python.py?raw';
import queriesGrammar from '../../../examples/queries.langue?raw';
import queriesInput from '../../../examples/queries.q?raw';
import sqlGrammar from '../../../examples/sql.langue?raw';
import sqlInput from '../../../examples/sql.sql?raw';
import strukGrammar from '../../../examples/struk.langue?raw';
import strukInput from '../../../examples/struk.struk?raw';
import tomlGrammar from '../../../examples/toml.langue?raw';
import tomlInput from '../../../examples/toml.toml?raw';
import modulesGeometry from '../examples/modules/geometry.mod?raw';
import modulesMain from '../examples/modules/main.mod?raw';
import nixDefault from '../examples/nix/default.nix?raw';
import nixLib from '../examples/nix/lib.nix?raw';
import type { File } from './files';

export type Example = {
  files: File[];
  grammars: File[];
  input: string;
  name: string;
};

const example = (
  name: string,
  grammar: string,
  path: string,
  input: string
): Example => ({
  files: [{ name: path, text: input }],
  grammars: [{ name: `${name}.langue`, text: grammar }],
  input,
  name,
});

export const examples: Example[] = [
  example('json', jsonGrammar, 'json.json', jsonInput),
  example('lua', luaGrammar, 'lua.lua', luaInput),
  example('graphql', graphqlGrammar, 'graphql.graphql', graphqlInput),
  example('just', justGrammar, 'just.just', justInput),
  example('langue', langueGrammar, 'json.langue', jsonGrammar),
  {
    files: [
      { name: 'main.mod', text: modulesMain },
      { name: 'geometry.mod', text: modulesGeometry },
    ],
    grammars: [{ name: 'modules.langue', text: modulesGrammar }],
    input: modulesInput,
    name: 'modules',
  },
  example('toml', tomlGrammar, 'toml.toml', tomlInput),
  example('ini', iniGrammar, 'ini.ini', iniInput),
  example('sql', sqlGrammar, 'sql.sql', sqlInput),
  example('struk', strukGrammar, 'struk.struk', strukInput),
  example('python', pythonGrammar, 'python.py', pythonInput),
  example('queries', queriesGrammar, 'queries.q', queriesInput),
  {
    files: [
      { name: 'package.nix', text: nixInput },
      { name: 'default.nix', text: nixDefault },
      { name: 'lib.nix', text: nixLib },
    ],
    grammars: [{ name: 'nix.langue', text: nixGrammar }],
    input: nixInput,
    name: 'nix',
  },
];

export const langue = langueGrammar;
