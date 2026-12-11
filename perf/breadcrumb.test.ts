import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0111 Breadcrumb: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0111" } });
  await measure(app, "0111 Breadcrumb mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0111 BREADCRUMB");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
