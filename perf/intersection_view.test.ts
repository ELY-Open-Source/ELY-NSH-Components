import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2472 IntersectionView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2472" } });
  await measure(app, "2472 IntersectionView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2472 INTERSECTIONVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
