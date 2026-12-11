import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1579 ConditionBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1579" } });
  await measure(app, "1579 ConditionBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1579 CONDITIONBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
