import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0604 SimilarProducts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0604" } });
  await measure(app, "0604 SimilarProducts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0604 SIMILARPRODUCTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
