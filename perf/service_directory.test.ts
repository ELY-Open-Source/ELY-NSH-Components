import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2413 ServiceDirectory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2413" } });
  await measure(app, "2413 ServiceDirectory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2413 SERVICEDIRECTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
