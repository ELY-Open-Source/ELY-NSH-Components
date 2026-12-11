import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0770 YardMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0770" } });
  await measure(app, "0770 YardMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0770 YARDMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
