import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0989 ClassRoster: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0989" } });
  await measure(app, "0989 ClassRoster mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0989 CLASSROSTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
