import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1494 ClipCreator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1494" } });
  await measure(app, "1494 ClipCreator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1494 CLIPCREATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
