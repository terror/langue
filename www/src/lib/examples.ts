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
import sqlGrammar from '../../../examples/sql.langue?raw';
import sqlInput from '../../../examples/sql.sql?raw';
import tomlGrammar from '../../../examples/toml.langue?raw';
import tomlInput from '../../../examples/toml.toml?raw';

export type Example = {
  grammar: string;
  input: string;
  name: string;
};

export const examples: Example[] = [
  { grammar: jsonGrammar, input: jsonInput, name: 'json' },
  { grammar: luaGrammar, input: luaInput, name: 'lua' },
  { grammar: graphqlGrammar, input: graphqlInput, name: 'graphql' },
  { grammar: justGrammar, input: justInput, name: 'just' },
  { grammar: langueGrammar, input: jsonGrammar, name: 'langue' },
  { grammar: modulesGrammar, input: modulesInput, name: 'modules' },
  { grammar: tomlGrammar, input: tomlInput, name: 'toml' },
  { grammar: iniGrammar, input: iniInput, name: 'ini' },
  { grammar: sqlGrammar, input: sqlInput, name: 'sql' },
];

export const langue = langueGrammar;
