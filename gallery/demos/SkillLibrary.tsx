import { View } from "nsh";
import { SkillLibrary } from "ely/ai";
import { sample } from "../samples/ai";

/** 2576 SkillLibrary: the skills an agent can load: a search, the categories to filter by, and a card for each skill with what it does. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkillLibrary names={sample.skill_names} notes={sample.skill_notes} categories={sample.skill_categories} />
      <SkillLibrary names={sample.skill_names} notes={sample.skill_notes} categories={sample.skill_categories} variant="masonry" />
    </View>
  );
}
