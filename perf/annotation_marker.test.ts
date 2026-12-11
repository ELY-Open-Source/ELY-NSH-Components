import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1082 AnnotationMarker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1082" } });
  await measure(app, "1082 AnnotationMarker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1082 ANNOTATIONMARKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
