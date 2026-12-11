import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2320 StringCurrent: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2320" } });
  await measure(app, "2320 StringCurrent mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2320 STRINGCURRENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
