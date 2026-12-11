import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1492 MultistreamTargets: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1492" } });
  await measure(app, "1492 MultistreamTargets mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1492 MULTISTREAMTARGETS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
