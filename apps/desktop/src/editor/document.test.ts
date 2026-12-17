import { describe, expect, it } from "vitest";
import {
  addShape,
  clampRect,
  contentBounds,
  createDocument,
  cropTo,
  eraseArea,
  imageBounds,
  loadDocument,
  rectFromPoints,
  removeShapes,
  SCHEMA_VERSION,
  translateShape,
  unionRect,
  updateShape,
  type ArrowShape,
  type RectShape,
} from "./document";

const rect: RectShape = {
  id: "r1",
  layer: "l1",
  type: "rect",
  x: 1,
  y: 2,
  width: 3,
  height: 4,
  stroke: "#000",
  strokeWidth: 2,
};

const arrow: ArrowShape = {
  id: "a1",
  layer: "l1",
  type: "arrow",
  points: [-50, -20, 10, 10],
  stroke: "#000",
  strokeWidth: 2,
};

describe("document", () => {
  it("adds, updates and removes shapes immutably", () => {
    const empty = createDocument(100, 50);
    const one = addShape(empty, rect);
    expect(empty.objects).toHaveLength(0);
    const moved = updateShape(one, "r1", { x: 10 });
    expect(moved.objects[0]).toMatchObject({ x: 10, y: 2 });
    expect(one.objects[0]).toMatchObject({ x: 1 });
    expect(removeShapes(moved, ["r1"]).objects).toHaveLength(0);
  });

  it("migrates version 1 documents into one layer", () => {
    const { layer: _, ...v1Rect } = rect;
    const stored = { schemaVersion: 1, erased: [{ x: 1, y: 1, width: 5, height: 5 }], objects: [v1Rect] };
    const doc = loadDocument(stored, 100, 50);
    expect(doc.schemaVersion).toBe(SCHEMA_VERSION);
    expect(doc.layers.map((l) => l.name)).toEqual(["Original"]);
    expect(doc.objects).toEqual([{ ...rect, layer: doc.layers[0].id }]);
    // Early version 2 documents named the base layer "Ebene 1".
    const early = loadDocument({ schemaVersion: 2, layers: [{ id: "l1", name: "Ebene 1", visible: true, locked: false }], objects: [] }, 100, 50);
    expect(early.layers[0].name).toBe("Original");
    expect(doc.erased).toHaveLength(1);
    expect(doc.canvas).toEqual({ width: 100, height: 50 });
  });

  it("loads version 2 documents and rejects unknown versions", () => {
    const layers = [{ id: "l1", name: "A", visible: false, locked: true }];
    const doc = loadDocument({ schemaVersion: 2, layers, objects: [rect, { ...arrow, layer: "gone" }] }, 100, 50);
    expect(doc.layers).toEqual(layers);
    expect(doc.objects.map((s) => s.layer)).toEqual(["l1", "l1"]);
    expect(loadDocument({ schemaVersion: 1, objects: [] }, 100, 50).erased).toEqual([]);
    expect(loadDocument({ schemaVersion: 99, objects: [rect] }, 100, 50).objects).toEqual([]);
    expect(loadDocument(null, 100, 50).objects).toEqual([]);
  });

  it("translates shapes", () => {
    expect(translateShape(rect, 5, -2)).toMatchObject({ x: 6, y: 0, width: 3 });
    expect(translateShape(arrow, 1, 1).points).toEqual([-49, -19, 11, 11]);
  });

  it("normalizes drag rectangles", () => {
    expect(rectFromPoints(10, 20, 4, 5)).toEqual({ x: 4, y: 5, width: 6, height: 15 });
  });

  it("clamps rectangles to the canvas", () => {
    expect(clampRect({ x: -5, y: 40.4, width: 30, height: 30 }, 20, 50)).toEqual({
      x: 0,
      y: 40,
      width: 20,
      height: 10,
    });
    expect(clampRect({ x: -50, y: 0, width: 10, height: 10 }, 20, 50).width).toBe(0);
  });

  it("unions rectangles", () => {
    expect(unionRect({ x: 0, y: 0, width: 10, height: 10 }, { x: -5, y: 5, width: 5, height: 20 })).toEqual({
      x: -5,
      y: 0,
      width: 15,
      height: 25,
    });
    expect(unionRect(null, null)).toBeNull();
  });
});

describe("erasing and bounds", () => {
  const doc = createDocument(100, 50);

  it("shrinks the image when an edge strip is deleted", () => {
    const bottom = eraseArea(doc, { x: -10, y: 30, width: 200, height: 100 });
    expect(bottom.erased).toEqual([{ x: 0, y: 30, width: 100, height: 20 }]);
    expect(imageBounds(bottom)).toEqual({ x: 0, y: 0, width: 100, height: 30 });
  });

  it("keeps the size when a hole is deleted", () => {
    expect(imageBounds(eraseArea(doc, { x: 10, y: 10, width: 20, height: 20 }))).toEqual({
      x: 0,
      y: 0,
      width: 100,
      height: 50,
    });
  });

  it("combines deletions", () => {
    let d = eraseArea(doc, { x: 0, y: 0, width: 60, height: 50 });
    d = eraseArea(d, { x: 50, y: 0, width: 50, height: 25 });
    expect(imageBounds(d)).toEqual({ x: 60, y: 25, width: 40, height: 25 });
    expect(imageBounds(eraseArea(d, { x: 0, y: 0, width: 100, height: 50 }))).toBeNull();
  });

  it("removes shapes inside the deleted area only", () => {
    const d = eraseArea(addShape(addShape(doc, rect), arrow), { x: 0, y: 0, width: 20, height: 20 });
    expect(d.objects.map((s) => s.id)).toEqual(["a1"]);
  });

  it("ignores areas that hit nothing", () => {
    expect(eraseArea(doc, { x: 500, y: 500, width: 10, height: 10 })).toBe(doc);
  });

  it("grows beyond the image with shapes outside of it", () => {
    const bounds = contentBounds(addShape(doc, arrow))!;
    expect(bounds.x).toBeLessThan(-50);
    expect(bounds.y).toBeLessThan(-20);
    expect(bounds.x + bounds.width).toBe(100);
    expect(bounds.y + bounds.height).toBe(50);
  });
});

describe("cropping with the frame", () => {
  const doc = createDocument(100, 50);

  it("cuts off the image outside the new area for good", () => {
    const cropped = cropTo(doc, { x: 20, y: 0, width: 80, height: 50 });
    expect(cropped.area).toEqual({ x: 20, y: 0, width: 80, height: 50 });
    expect(imageBounds(cropped)).toEqual({ x: 20, y: 0, width: 80, height: 50 });
    // Dragging the edge back out adds empty space; the image stays cut.
    const widened = cropTo(cropped, { x: -30, y: 0, width: 130, height: 50 });
    expect(contentBounds(widened)).toEqual({ x: -30, y: 0, width: 130, height: 50 });
    expect(imageBounds(widened)).toEqual({ x: 20, y: 0, width: 80, height: 50 });
  });

  it("adds empty space beyond the image", () => {
    const grown = cropTo(doc, { x: -10, y: -10, width: 120, height: 70 });
    expect(grown.erased).toEqual([]);
    expect(contentBounds(grown)).toEqual({ x: -10, y: -10, width: 120, height: 70 });
  });

  it("removes shapes lying completely outside", () => {
    const d = cropTo(addShape(addShape(doc, rect), arrow), { x: 5, y: 0, width: 95, height: 50 });
    expect(d.objects.map((s) => s.id)).toEqual(["a1"]);
  });

  it("keeps the area when saved and loaded", () => {
    const cropped = cropTo(doc, { x: 10.4, y: 5, width: 50, height: 20 });
    expect(loadDocument(JSON.parse(JSON.stringify(cropped)), 100, 50).area).toEqual({ x: 10, y: 5, width: 50, height: 20 });
    expect(loadDocument({ ...doc, area: { x: 0, y: 0, width: 0, height: 5 } }, 100, 50).area).toBeUndefined();
  });
});
