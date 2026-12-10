import { View } from "nsh";
import { GraphqlPlayground } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1221 GraphqlPlayground: trying GraphQL: a menu of saved operations, a run key that spins while it runs, the query in an editor, and the result as a JSON tree. */
export function Demo() {
  return (
    <View class="gap-6">
      <GraphqlPlayground operations={sample.gql_operations} queries={sample.gql_queries} result={sample.gql_result} />
      <GraphqlPlayground operations={sample.gql_operations} queries={sample.gql_queries} result={sample.gql_result} running={true} variant="text" />
    </View>
  );
}
