import { View } from "nsh";
import { OntologyBrowser } from "ely/ai";
import { sample } from "../samples/ai";

/** 2579 OntologyBrowser: an ontology: the path to the class open, the classes as an outline with their instances and properties, to open one. */
export function Demo() {
  return (
    <View class="gap-6">
      <OntologyBrowser path={sample.onto_path} classes={sample.onto_classes} depths={[0, 1, 1, 2, 0]} instances={sample.onto_instances} properties={sample.onto_properties} />
      <OntologyBrowser path={sample.onto_path} classes={sample.onto_classes} depths={[0, 1, 1, 2, 0]} instances={sample.onto_instances} properties={sample.onto_properties} variant="outline" />
    </View>
  );
}
