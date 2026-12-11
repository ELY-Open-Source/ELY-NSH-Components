import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0697 ReviewModeration: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0697" } });
  await measure(app, "0697 ReviewModeration mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0697 REVIEWMODERATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
