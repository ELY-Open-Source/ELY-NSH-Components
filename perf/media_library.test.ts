import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2056 MediaLibrary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2056" } });
  await measure(app, "2056 MediaLibrary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2056 MEDIALIBRARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
