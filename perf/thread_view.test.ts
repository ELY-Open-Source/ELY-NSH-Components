import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1905 ThreadView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1905" } });
  await measure(app, "1905 ThreadView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1905 THREADVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
