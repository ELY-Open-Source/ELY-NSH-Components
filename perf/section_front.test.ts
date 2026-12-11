import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1967 SectionFront: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1967" } });
  await measure(app, "1967 SectionFront mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1967 SECTIONFRONT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
