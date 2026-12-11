import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0709 ExceptionAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0709" } });
  await measure(app, "0709 ExceptionAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0709 EXCEPTIONALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
