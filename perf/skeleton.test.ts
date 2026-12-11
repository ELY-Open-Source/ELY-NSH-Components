import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0079 Skeleton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0079" } });
  await measure(app, "0079 Skeleton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0079 SKELETON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
