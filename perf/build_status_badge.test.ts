import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1182 BuildStatusBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1182" } });
  await measure(app, "1182 BuildStatusBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1182 BUILDSTATUSBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
