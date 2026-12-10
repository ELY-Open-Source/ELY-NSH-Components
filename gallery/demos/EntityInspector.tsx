import { View } from "nsh";
import { EntityInspector } from "ely/game";
import { sample } from "../samples/game";

/** 2171 EntityInspector: the selected object's components in folding sections, transform, renderer, collider and script, each field edited in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <EntityInspector entity={sample.entities[0]} counts={[3, 2, 2, 1]} fields={sample.inspector_fields} values={sample.inspector_values} />
      <EntityInspector entity={sample.entities[1]} counts={[3, 2, 2, 1]} fields={sample.inspector_fields} values={sample.inspector_values} variant="flush" />
    </View>
  );
}
