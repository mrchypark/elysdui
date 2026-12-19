import assert from 'node:assert/strict';
import test from 'node:test';
import {
  interpolateCurve,
  symbolPath,
  polarModel,
  treeChartModel,
  streamgraphModel,
  voronoiModel,
  geoChartModel,
  advancedChartModel,
} from '../../assets/ely-chart-helpers.js';

test('interpolateCurve handles linear, step, and monotone curves', () => {
  const pts = [{ x: 0, y: 10 }, { x: 50, y: 30 }, { x: 100, y: 20 }];
  assert.equal(interpolateCurve(pts, 'linear'), 'M0,10L50,30L100,20');
  assert.equal(interpolateCurve(pts, 'step'), 'M0,10H50V30H100V20');
  assert.match(interpolateCurve(pts, 'monotone'), /^M0,10C/);
});

test('symbolPath emits valid SVG paths for all marker kinds', () => {
  for (const kind of ['circle', 'square', 'diamond', 'triangle', 'cross']) {
    const d = symbolPath(kind, 10, 20, 4);
    assert.ok(d.startsWith('M'), `expected SVG path for ${kind}, got ${d}`);
  }
});

test('polarModel, treeChartModel, streamgraphModel, voronoiModel, geoChartModel, advancedChartModel', () => {
  assert.equal(polarModel([{ label: 'A', value: 10 }, { label: 'B', value: 20 }]).segments.length, 2);
  const tree = treeChartModel({ label: 'root', children: [{ label: 'a' }, { label: 'b' }] });
  assert.equal(tree.nodes.length, 3);
  assert.equal(tree.edges.length, 2);
  assert.equal(streamgraphModel([{ label: 's1', values: [1, 2, 3] }, { label: 's2', values: [2, 1, 2] }]).paths.length, 2);
  assert.equal(voronoiModel([{ label: 'p1', x: 50, y: 40 }, { label: 'p2', x: 200, y: 80 }]).segments.length, 2);
  assert.deepEqual(geoChartModel([{ label: 'Origin', lon: 0, lat: 0 }], { width: 320, height: 160 }).points[0], { label: 'Origin', x: 160, y: 80, r: 3 });
  assert.ok(advancedChartModel([1, 4, 2, 8], { curve: 'monotone' }).path.startsWith('M'));
});
