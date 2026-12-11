import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0932 CourseCatalog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0932" } });
  await measure(app, "0932 CourseCatalog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0932 COURSECATALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
