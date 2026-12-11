import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0117 BackButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0117" } });
  await measure(app, "0117 BackButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0117 BACKBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
