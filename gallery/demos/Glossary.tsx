import { View } from "nsh";
import { Glossary } from "ely/education";
import { sample } from "../samples/education";

/** 0947 Glossary: a course's terms A to Z: a search and letter chips that narrow them, the terms filed under their first letter with sticky letter bands, and the term chosen with its meaning. */
export function Demo() {
  return (
    <View class="gap-6">
      <Glossary terms={sample.terms} meanings={sample.meanings} />
      <Glossary terms={sample.terms} meanings={sample.meanings} variant="rule" />
    </View>
  );
}
