import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1807 LocateMe: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1807" } });
  await measure(app, "1807 LocateMe mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1807 LOCATEME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
