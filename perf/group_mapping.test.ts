import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1100 GroupMapping: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1100" } });
  await measure(app, "1100 GroupMapping mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1100 GROUPMAPPING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
