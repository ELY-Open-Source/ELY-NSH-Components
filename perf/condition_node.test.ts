import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2607 ConditionNode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2607" } });
  await measure(app, "2607 ConditionNode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2607 CONDITIONNODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
