import {
  BufferAttribute,
  BufferGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  DirectionalLight,
  DoubleSide,
  DynamicDrawUsage,
  HemisphereLight,
  IcosahedronGeometry,
  InstancedMesh,
  LineBasicMaterial,
  LineLoop,
  Matrix4,
  Mesh,
  MeshLambertMaterial,
  PerspectiveCamera,
  Plane,
  Quaternion,
  Raycaster,
  Scene as World,
  Vector2,
  Vector3,
  WebGLRenderer,
} from "three";
import type { Found, Truss } from "./roof.worker";
import { STEPS, pointAt, type Point, type Surface } from "./surface";

export type Picture = { surface: Surface; truss?: Truss; found?: Found };

/** What's drawn, and how. */
export type View = {
  roofing?: boolean;
  truss?: boolean;
  /** An arrow on every upper node. */
  loads?: boolean;
  /** Stretched and squashed members in their own colours, once there are forces. */
  forces?: boolean;
  /** Every tube as thick as it was sized, instead of all alike. */
  sizes?: boolean;
};

export type Colours = Record<"ink" | "faint" | "line" | "accent" | "danger" | "stretched" | "squashed", string>;

const GROUND = -9;
/** About how high roofs go, for fitting them in view. */
const EAVES = 4;
/** How much of the view the roof may fill. */
const MARGIN = 0.98;
/** Tubes are drawn twice their real thickness, or most would be thinner than a pixel. */
const THICKER = 2;
const EVEN_RADIUS = 0.075;
const UP = new Vector3(0, 1, 0);
const FIELD_OF_VIEW = 28;

/** Many of the same small shape, each stretched into place. Grows when it needs more. */
class Pieces {
  private mesh?: InstancedMesh;
  private count = 0;
  private readonly matrix = new Matrix4();
  private readonly turn = new Quaternion();

  constructor(
    private readonly world: World,
    private readonly geometry: BufferGeometry,
  ) {}

  /** Starts again, with room for this many. */
  begin(most: number) {
    this.count = 0;
    if (!this.mesh || this.mesh.instanceMatrix.count < most) {
      this.remove();
      this.mesh = new InstancedMesh(this.geometry, new MeshLambertMaterial(), Math.ceil(most * 1.25));
      this.mesh.instanceMatrix.setUsage(DynamicDrawUsage);
      // It moves after it's made, so three.js would otherwise judge it by where it first was.
      this.mesh.frustumCulled = false;
      this.world.add(this.mesh);
    }
  }

  /** One lying from `a` to `b`. */
  between(a: Vector3, b: Vector3, radius: number, colour: Color) {
    const along = b.clone().sub(a);
    const length = along.length();
    this.turn.setFromUnitVectors(UP, along.divideScalar(length || 1));
    this.place(a.clone().lerp(b, 0.5), new Vector3(radius, length, radius), colour);
  }

  at(place: Vector3, radius: number, colour: Color) {
    this.turn.identity();
    this.place(place, new Vector3(radius, radius, radius), colour);
  }

  private place(place: Vector3, size: Vector3, colour: Color) {
    this.mesh!.setMatrixAt(this.count, this.matrix.compose(place, this.turn, size));
    this.mesh!.setColorAt(this.count++, colour);
  }

  end() {
    const mesh = this.mesh!;
    mesh.count = this.count;
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
  }

  remove() {
    if (!this.mesh) return;
    this.world.remove(this.mesh);
    (this.mesh.material as MeshLambertMaterial).dispose();
    this.mesh.dispose();
  }

  dispose() {
    this.remove();
    this.geometry.dispose();
  }
}

/** The roof in 3D. It draws only when something changes. */
export class Scene {
  /** Which way it's seen from: around, and up from the horizon. */
  around = -1.05;
  tilt = 0.36;

  /** Pixels to keep clear at the top, for what's laid over it there. */
  inset = 0;

  private readonly renderer: WebGLRenderer;
  private readonly world = new World();
  private readonly camera = new PerspectiveCamera(FIELD_OF_VIEW, 1, 1, 500);
  private readonly tubes = new Pieces(this.world, new CylinderGeometry(1, 1, 1, 8, 1));
  private readonly balls = new Pieces(this.world, new IcosahedronGeometry(1, 1));
  private readonly points = new Pieces(this.world, new ConeGeometry(1, 1, 10));
  private readonly roofing: Mesh<BufferGeometry, MeshLambertMaterial>;
  private readonly rim = new LineLoop(new BufferGeometry(), new LineBasicMaterial());
  private readonly plan = new LineLoop(new BufferGeometry(), new LineBasicMaterial());
  private readonly middle = new Vector3(20, 15, -3.5);
  private reach = 25;
  private size = { width: 1, height: 1 };
  private frame = 0;

  /** `drawn` hears of every new frame, to move what's laid over it. Throws where there's no WebGL. */
  constructor(
    canvas: HTMLCanvasElement,
    private readonly drawn: () => void,
  ) {
    this.renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true });
    this.renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    this.camera.up.set(0, 0, 1);

    const sun = new DirectionalLight(0xffffff, 1.6);
    sun.position.set(-30, -50, 80);
    const sky = new HemisphereLight(0xffffff, 0xffffff, 2.2);
    sky.position.set(0, 0, 1);
    this.world.add(sun, sky);

    const roofing = new BufferGeometry();
    const corners: number[] = [];
    const row = STEPS + 1;
    for (let i = 0; i < STEPS; i++) {
      for (let j = 0; j < STEPS; j++) {
        const at = i * row + j;
        corners.push(at, at + row, at + row + 1, at, at + row + 1, at + 1);
      }
    }
    roofing.setIndex(corners);
    roofing.setAttribute("position", new BufferAttribute(new Float32Array(3 * row * row), 3));
    this.roofing = new Mesh(roofing, new MeshLambertMaterial({ transparent: true, side: DoubleSide, depthWrite: false }));
    this.roofing.frustumCulled = this.rim.frustumCulled = this.plan.frustumCulled = false;
    this.world.add(this.roofing, this.rim, this.plan);
  }

  show({ surface, truss, found }: Picture, view: View, colours: Colours) {
    const ink = new Color(colours.ink);
    const faint = new Color(colours.faint);
    const accent = new Color(colours.accent);

    // The roof itself, its edge, and its shadow of an outline on the ground.
    const positions = this.roofing.geometry.getAttribute("position") as BufferAttribute;
    positions.set(surface);
    positions.needsUpdate = true;
    this.roofing.geometry.computeVertexNormals();
    this.roofing.visible = !!view.roofing;
    this.roofing.material.color = accent;
    this.roofing.material.opacity = view.truss ? 0.16 : 0.5;
    const edge = rimOf(surface);
    this.rim.geometry.setFromPoints(edge);
    this.rim.material.color = view.truss ? faint : ink;
    this.plan.geometry.setFromPoints(edge.map(({ x, y }) => new Vector3(x, y, GROUND)));
    this.plan.material.color = new Color(colours.line);
    this.reach = Math.max(25, ...edge.map(({ x, y }) => Math.hypot(x - this.middle.x, y - this.middle.y) + 1));

    const nodes = Array.from({ length: (truss?.nodes.length ?? 0) / 3 }, (_, at) => new Vector3().fromArray(truss!.nodes, 3 * at));
    const members = truss?.layers.length ?? 0;
    const arrows = view.loads ? nodes.length : 0;
    this.tubes.begin(members + nodes.length + 1);
    this.balls.begin(nodes.length + 1);
    this.points.begin(arrows + 1);
    if (truss) {
      for (const node of truss.supports) {
        // With no truss drawn to stand under, a column goes on up to the roof.
        const head = view.truss ? nodes[node] : overhead(surface, nodes[node]);
        this.tubes.between(new Vector3(head.x, head.y, Math.min(GROUND, head.z - 0.5)), head, 0.28, ink);
      }
      if (view.truss) this.members(truss, nodes, found, view, colours);
      if (arrows) {
        const upper = new Set<number>();
        truss.layers.forEach((layer, member) => {
          if (layer === 0) upper.add(truss.ends[2 * member]).add(truss.ends[2 * member + 1]);
        });
        const lift = (node: Vector3, by: number) => node.clone().setZ(node.z + by);
        for (const at of upper) {
          this.tubes.between(lift(nodes[at], 1), lift(nodes[at], 2.6), 0.06, accent);
          this.points.between(lift(nodes[at], 1.1), lift(nodes[at], 0.2), 0.25, accent);
        }
      }
    }
    this.tubes.end();
    this.balls.end();
    this.points.end();
    this.draw();
  }

  private members({ ends, layers }: Truss, nodes: Vector3[], found: Found | undefined, view: View, colours: Colours) {
    const ink = new Color(colours.ink);
    const faint = new Color(colours.faint);
    const danger = new Color(colours.danger);
    const [stretched, squashed] = [new Color(colours.stretched), new Color(colours.squashed)];
    const forces = view.forces && found && !found.failure ? found.forces : undefined;
    const diameters = view.sizes && found && !found.failure ? found.diameters : undefined;
    const weak = found?.failure ? found.weakMember : undefined;
    const largest = forces?.reduce((most, force) => Math.max(most, Math.abs(force)), 0) || 1;
    layers.forEach((layer, member) => {
      let colour = layer === 0 ? ink : faint;
      if (forces) {
        const share = Math.sqrt(Math.abs(forces[member]) / largest);
        colour = faint.clone().lerp(forces[member] > 0 ? stretched : squashed, Math.min(1, 0.15 + 1.2 * share));
      }
      let radius = diameters ? (diameters[member] / 2000) * THICKER : EVEN_RADIUS;
      if (member === weak) [colour, radius] = [danger, 0.3];
      this.tubes.between(nodes[ends[2 * member]], nodes[ends[2 * member + 1]], radius, colour);
    });
    for (const node of nodes) this.balls.at(node, diameters ? 0.16 : 0.12, faint);
  }

  resize(width: number, height: number) {
    this.size = { width, height };
    this.renderer.setSize(width, height, false);
    this.draw();
  }

  /** Draws at the next chance, however many times it's asked. */
  draw() {
    this.frame ||= requestAnimationFrame(() => {
      this.frame = 0;
      this.aim();
      this.renderer.render(this.world, this.camera);
      this.drawn();
    });
  }

  /**
   * As near as it can be with everything in view: the ground and the roof fit however the roof is turned, so
   * turning it never zooms.
   */
  private aim() {
    const { width, height } = this.size;
    const half = MARGIN * Math.tan((FIELD_OF_VIEW * Math.PI) / 360);
    const [wide, tall] = [(half * width) / height, (half * (height - this.inset)) / height];
    const [sin, cos] = [Math.sin(this.tilt), Math.cos(this.tilt)];
    let away = 0;
    for (const z of [GROUND, EAVES]) {
      for (let angle = 0; angle < Math.PI * 2; angle += Math.PI / 12) {
        // Across the view, towards the camera and up, before it's tilted.
        const [across, near, up] = [this.reach * Math.sin(angle), this.reach * Math.cos(angle), z - this.middle.z];
        const [nearer, higher] = [near * cos + up * sin, up * cos - near * sin];
        away = Math.max(away, nearer + Math.abs(across) / wide, nearer + Math.abs(higher) / tall);
      }
    }
    this.camera.aspect = width / height;
    this.camera.setViewOffset(width, height, 0, -this.inset / 2, width, height);
    this.camera.position.set(
      this.middle.x + away * cos * Math.cos(this.around),
      this.middle.y + away * cos * Math.sin(this.around),
      this.middle.z + away * sin,
    );
    this.camera.lookAt(this.middle);
    this.camera.updateProjectionMatrix();
    this.camera.updateMatrixWorld();
  }

  /** Where a point of the roof is on the canvas, in CSS pixels. */
  project([x, y, z]: Point): [number, number] {
    const seen = new Vector3(x, y, z).project(this.camera);
    return [((seen.x + 1) / 2) * this.size.width, ((1 - seen.y) / 2) * this.size.height];
  }

  /** The point at this height under a pixel, if the pixel looks down on it. */
  under([x, y]: [number, number], height: number): Point | undefined {
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2((x / this.size.width) * 2 - 1, 1 - (y / this.size.height) * 2), this.camera);
    const hit = ray.ray.intersectPlane(new Plane(new Vector3(0, 0, 1), -height), new Vector3());
    return hit ? [hit.x, hit.y, hit.z] : undefined;
  }

  dispose() {
    cancelAnimationFrame(this.frame);
    for (const pieces of [this.tubes, this.balls, this.points]) pieces.dispose();
    for (const thing of [this.roofing, this.rim, this.plan]) {
      thing.geometry.dispose();
      (thing.material as MeshLambertMaterial | LineBasicMaterial).dispose();
    }
    this.renderer.dispose();
  }
}

/** The roof's own point nearest above this one. */
function overhead(surface: Surface, { x, y }: Vector3): Vector3 {
  let [nearest, away] = [0, Infinity];
  for (let at = 0; at < surface.length; at += 3) {
    const distance = Math.hypot(surface[at] - x, surface[at + 1] - y);
    if (distance < away) [nearest, away] = [at, distance];
  }
  return new Vector3(x, y, surface[nearest + 2]);
}

/** Every point along the roof's edge, in order. */
function rimOf(surface: Surface): Vector3[] {
  const along = Array.from({ length: STEPS }, (_, at) => at);
  const places = [
    ...along.map((at) => [at, 0]),
    ...along.map((at) => [STEPS, at]),
    ...along.map((at) => [STEPS - at, STEPS]),
    ...along.map((at) => [0, STEPS - at]),
  ];
  return places.map(([i, j]) => new Vector3(...pointAt(surface, i, j)));
}
