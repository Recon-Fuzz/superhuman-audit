/**
 * Export a SetupConfig as a deployment-ready JSON specification.
 * Ported from cc-web/lib/export-setup-config.ts, adapted for the Lit app.
 */

import type {
  ContractInfo, SetupConfig, ContractRelation, ParamValueSource,
} from '../types';

/** Topological sort of contract names based on relations. */
function topoSort(
  contractNames: string[],
  relations: ContractRelation[],
): { sorted: string[]; cycles: string[] } {
  const adj = new Map<string, string[]>();
  const inDeg = new Map<string, number>();

  for (const name of contractNames) {
    adj.set(name, []);
    inDeg.set(name, 0);
  }

  for (const rel of relations) {
    if (!adj.has(rel.source) || !adj.has(rel.target)) continue;
    adj.get(rel.source)!.push(rel.target);
    inDeg.set(rel.target, (inDeg.get(rel.target) || 0) + 1);
  }

  const queue: string[] = [];
  for (const [name, deg] of inDeg) {
    if (deg === 0) queue.push(name);
  }

  const sorted: string[] = [];
  while (queue.length > 0) {
    queue.sort();
    const node = queue.shift()!;
    sorted.push(node);
    for (const neighbor of adj.get(node) || []) {
      const newDeg = (inDeg.get(neighbor) || 1) - 1;
      inDeg.set(neighbor, newDeg);
      if (newDeg === 0) queue.push(neighbor);
    }
  }

  const cycles = contractNames.filter(n => !sorted.includes(n));
  return { sorted: [...sorted, ...cycles], cycles };
}

function resolveParamSource(
  source: ParamValueSource,
  config: SetupConfig,
): { kind: string; description: string } {
  switch (source.kind) {
    case 'asset': {
      if (source.assetId === 'all') return { kind: 'asset', description: 'Any asset' };
      const asset = config.assets.find(a => a.id === source.assetId);
      return {
        kind: 'asset',
        description: asset
          ? `Asset: ${asset.name} (${asset.decimals} decimals, ${asset.role})`
          : `Asset: ${source.assetId}`,
      };
    }
    case 'actor': {
      if (source.actorId === 'all') return { kind: 'actor', description: 'Any actor' };
      const actor = config.actors.find(a => a.id === source.actorId);
      return {
        kind: 'actor',
        description: actor ? `Actor: ${actor.name}` : `Actor: ${source.actorId}`,
      };
    }
    case 'contractAddress':
      return { kind: 'contractAddress', description: `Address of ${source.contractName}` };
    case 'relatedContract':
      return { kind: 'relatedContract', description: 'Any related contract' };
    case 'constant':
      return { kind: 'constant', description: `${source.contractName}.${source.varName}` };
    case 'viewFunction':
      return { kind: 'viewFunction', description: `${source.contractName}.${source.functionName}()` };
    case 'concrete': {
      const desc = source.value
        + (source.minValue != null || source.maxValue != null
          ? ` (bounds: ${source.minValue ?? '?'} \u2013 ${source.maxValue ?? '?'})`
          : '');
      return { kind: 'concrete', description: desc };
    }
  }
}

export function exportSetupConfigSpec(
  config: SetupConfig,
  contracts: ContractInfo[],
): object {
  const activeContracts = Object.entries(config.contracts)
    .filter(([, setup]) => setup.classification !== 'discard')
    .map(([name]) => name);

  const { sorted: deploymentOrder, cycles } = topoSort(activeContracts, config.relations);

  const contractSpecs: Record<string, object> = {};
  for (const name of deploymentOrder) {
    const setup = config.contracts[name];
    if (!setup) continue;

    const contractInfo = contracts.find(c => c.name === name);
    const constructorArgs: Record<string, object> = {};

    if (setup.constructorArgs) {
      for (const [paramName, source] of Object.entries(setup.constructorArgs)) {
        if (source) {
          constructorArgs[paramName] = resolveParamSource(source, config);
        } else {
          constructorArgs[paramName] = { kind: 'unset', description: 'Not configured' };
        }
      }
    }

    const storageSlots: Record<string, object> = {};
    if (setup.storageSlots) {
      for (const [slotName, source] of Object.entries(setup.storageSlots)) {
        if (source) {
          storageSlots[slotName] = resolveParamSource(source, config);
        }
      }
    }

    contractSpecs[name] = {
      classification: setup.classification,
      file: contractInfo?.sourceFile || '',
      ...(setup.mockInterface ? { mockInterface: setup.mockInterface } : {}),
      constructorArgs,
      ...(Object.keys(storageSlots).length > 0 ? { storageSlots } : {}),
    };
  }

  return {
    version: '1.0',
    deploymentOrder,
    ...(cycles.length > 0 ? { cyclicDependencies: cycles } : {}),
    contracts: contractSpecs,
    relations: config.relations.map(r => ({
      source: r.source,
      target: r.target,
      cardinality: r.cardinality,
      type: r.relationType,
      ...(r.label ? { label: r.label } : {}),
    })),
    assets: config.assets.map(a => ({ name: a.name, decimals: a.decimals, role: a.role })),
    actors: config.actors.map(a => ({ name: a.name })),
  };
}
