import { View } from "nsh";
import { ErDiagram } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1227 ErDiagram: a database's shape: each table as a card listing its columns and types, and the foreign keys between them. */
export function Demo() {
  return (
    <View class="gap-6">
      <ErDiagram tables={sample.db_tables} columns={sample.er_columns} owners={sample.er_owners} types={sample.er_types} relations={sample.er_relations} />
      <ErDiagram tables={sample.db_tables} columns={sample.er_columns} owners={sample.er_owners} types={sample.er_types} relations={sample.er_relations} variant="ink" />
    </View>
  );
}
