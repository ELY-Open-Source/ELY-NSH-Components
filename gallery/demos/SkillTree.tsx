import { View } from "nsh";
import { SkillTree } from "ely/education";
import { sample } from "../samples/education";

/** 1027 SkillTree: skills that unlock one another: the tree of skills with locked ones dimmed, the skill chosen with what it needs first and its progress, and a key to start it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkillTree skills={sample.skill_names} parents={[0, 0, 0, 1, 1, 2, 3]} needs={sample.skill_needs} progress={[100, 100, 60, 30, 0, 0, 0]} locked={[4, 5, 6]} />
      <SkillTree skills={sample.skill_names} parents={[0, 0, 0, 1, 1, 2, 3]} needs={sample.skill_needs} progress={[100, 100, 60, 30, 0, 0, 0]} locked={[4, 5, 6]} variant="cells" />
    </View>
  );
}
