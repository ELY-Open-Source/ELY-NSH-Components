import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1328 MpeExpression: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1328" } });
  await measure(app, "1328 MpeExpression mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1328 MPEEXPRESSION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
