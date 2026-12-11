import { View } from "nsh";
import { CathodicProtection } from "ely/energy";
import { sample } from "../samples/energy";

/** 2409 CathodicProtection: cathodic protection: on and off potentials at each test post along the line, and the posts that miss the protection criterion, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <CathodicProtection posts={sample.test_posts} energized={[-1180, -1120, -1060, -990, -1150, -1210]} instant={[-940, -905, -862, -818, -921, -968]} />
      <CathodicProtection posts={sample.test_posts} energized={[-1180, -1120, -1060, -990, -1150, -1210]} instant={[-940, -905, -862, -818, -921, -968]} variant="area" />
    </View>
  );
}
