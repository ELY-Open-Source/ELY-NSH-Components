import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1933 HandRaiseQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1933" } });
  await measure(app, "1933 HandRaiseQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1933 HANDRAISEQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
