import { useEffect, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Loader2 } from 'lucide-react';
import {
  AgentSyncClient,
  AgentSyncScope,
  LinkStatus,
} from 'shared/types';
import { useUserSystem } from '@/components/ConfigProvider';
import { useProjects } from '@/hooks/useProjects';
import { useProjectRepos } from '@/hooks/useProjectRepos';
import { agentSyncApi } from '@/lib/api';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';

const clientOptions: { value: AgentSyncClient; label: string }[] = [
  { value: AgentSyncClient.CLAUDE, label: 'Claude' },
  { value: AgentSyncClient.CODEX, label: 'Codex' },
  { value: AgentSyncClient.FACTORY, label: 'Factory' },
  { value: AgentSyncClient.CURSOR, label: 'Cursor' },
  { value: AgentSyncClient.OPENCODE, label: 'OpenCode' },
];

const scopeOptions: { value: AgentSyncScope; label: string }[] = [
  { value: AgentSyncScope.GLOBAL, label: 'Global' },
  { value: AgentSyncScope.PROJECT, label: 'Project' },
  { value: AgentSyncScope.BOTH, label: 'Both' },
];

function statusBadgeVariant(status: string) {
  if (status === 'LINKED') return 'secondary';
  if (status === 'MISSING') return 'outline';
  return 'destructive';
}

export function SkillsSyncSettings() {
  const { t } = useTranslation('settings');
  const { config, updateAndSaveConfig } = useUserSystem();
  const { projects, isLoading: projectsLoading } = useProjects();

  const [scope, setScope] = useState<AgentSyncScope>(
    AgentSyncScope.BOTH
  );
  const [clients, setClients] = useState<AgentSyncClient[]>([]);
  const [syncBeforeRun, setSyncBeforeRun] = useState(false);
  const [copyMode, setCopyMode] = useState(false);
  const [selectedProjectId, setSelectedProjectId] = useState<string>('');
  const [selectedRepoId, setSelectedRepoId] = useState<string>('');
  const [statuses, setStatuses] = useState<LinkStatus[]>([]);
  const [loadingStatus, setLoadingStatus] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const { data: projectRepos = [] } = useProjectRepos(selectedProjectId, {
    enabled: !!selectedProjectId,
  });

  useEffect(() => {
    if (!config) return;
    setScope(config.agent_sync?.scope ?? AgentSyncScope.BOTH);
    setClients(config.agent_sync?.clients ?? []);
    setSyncBeforeRun(config.agent_sync?.sync_before_run ?? false);
    setCopyMode(config.agent_sync?.copy_mode ?? false);
  }, [config]);

  const requiresRepo = useMemo(
    () => scope === AgentSyncScope.PROJECT || scope === AgentSyncScope.BOTH,
    [scope]
  );

  const handleSave = async () => {
    if (!config) return;
    setSaving(true);
    setError(null);
    setSuccess(null);
    const ok = await updateAndSaveConfig({
      agent_sync: {
        scope,
        clients,
        sync_before_run: syncBeforeRun,
        copy_mode: copyMode,
      },
    });
    if (ok) {
      setSuccess('Settings saved.');
    } else {
      setError('Failed to save settings.');
    }
    setSaving(false);
  };

  const runStatus = async () => {
    setError(null);
    setSuccess(null);
    if (requiresRepo && !selectedRepoId) {
      setError('Select a repository for project scope.');
      return;
    }
    setLoadingStatus(true);
    try {
      const response = await agentSyncApi.getStatus({
        scope,
        repo_id: requiresRepo ? selectedRepoId : undefined,
        clients,
      });
      setStatuses(response.statuses);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load status.');
    } finally {
      setLoadingStatus(false);
    }
  };

  const runApply = async () => {
    setError(null);
    setSuccess(null);
    if (requiresRepo && !selectedRepoId) {
      setError('Select a repository for project scope.');
      return;
    }
    setLoadingStatus(true);
    try {
      await agentSyncApi.apply({
        scope,
        repo_id: requiresRepo ? selectedRepoId : undefined,
        clients,
        copy_mode: copyMode,
        force: true,
      });
      setSuccess('Sync applied.');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to apply sync.');
    } finally {
      setLoadingStatus(false);
    }
  };

  const runUndo = async () => {
    setError(null);
    setSuccess(null);
    if (requiresRepo && !selectedRepoId) {
      setError('Select a repository for project scope.');
      return;
    }
    setLoadingStatus(true);
    try {
      await agentSyncApi.undo({
        scope,
        repo_id: requiresRepo ? selectedRepoId : undefined,
      });
      setSuccess('Undo completed.');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to undo sync.');
    } finally {
      setLoadingStatus(false);
    }
  };

  const toggleClient = (client: AgentSyncClient, checked: boolean) => {
    setClients((prev) => {
      if (checked) {
        return prev.includes(client) ? prev : [...prev, client];
      }
      return prev.filter((item) => item !== client);
    });
  };

  if (projectsLoading) {
    return (
      <div className="flex items-center justify-center py-8">
        <Loader2 className="h-8 w-8 animate-spin" />
        <span className="ml-2">{t('settings.general.loading')}</span>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {error && (
        <Alert variant="destructive">
          <AlertDescription>{error}</AlertDescription>
        </Alert>
      )}

      {success && (
        <Alert variant="success">
          <AlertDescription className="font-medium">
            {success}
          </AlertDescription>
        </Alert>
      )}

      <Card>
        <CardHeader>
          <CardTitle>{t('settings.skillsSync.title')}</CardTitle>
          <CardDescription>{t('settings.skillsSync.description')}</CardDescription>
        </CardHeader>
        <CardContent className="space-y-5">
          <div className="space-y-2">
            <Label htmlFor="sync-scope">Scope</Label>
            <Select
              value={scope}
              onValueChange={(value) =>
                setScope(value as AgentSyncScope)
              }
            >
              <SelectTrigger id="sync-scope">
                <SelectValue placeholder="Select scope" />
              </SelectTrigger>
              <SelectContent>
                {scopeOptions.map((opt) => (
                  <SelectItem key={opt.value} value={opt.value}>
                    {opt.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          {requiresRepo && (
            <div className="space-y-3">
              <div className="space-y-2">
                <Label htmlFor="project-selector">Project</Label>
                <Select
                  value={selectedProjectId}
                  onValueChange={(value) => {
                    setSelectedProjectId(value);
                    setSelectedRepoId('');
                  }}
                >
                  <SelectTrigger id="project-selector">
                    <SelectValue placeholder="Select project" />
                  </SelectTrigger>
                  <SelectContent>
                    {projects.length > 0 ? (
                      projects.map((project) => (
                        <SelectItem key={project.id} value={project.id}>
                          {project.name}
                        </SelectItem>
                      ))
                    ) : (
                      <SelectItem value="no-projects" disabled>
                        No projects available
                      </SelectItem>
                    )}
                  </SelectContent>
                </Select>
              </div>

              <div className="space-y-2">
                <Label htmlFor="repo-selector">Repository</Label>
                <Select
                  value={selectedRepoId}
                  onValueChange={(value) => setSelectedRepoId(value)}
                  disabled={!selectedProjectId}
                >
                  <SelectTrigger id="repo-selector">
                    <SelectValue placeholder="Select repository" />
                  </SelectTrigger>
                  <SelectContent>
                    {projectRepos.length > 0 ? (
                      projectRepos.map((repo) => (
                        <SelectItem key={repo.id} value={repo.id}>
                          {repo.display_name}
                        </SelectItem>
                      ))
                    ) : (
                      <SelectItem value="no-repos" disabled>
                        No repositories available
                      </SelectItem>
                    )}
                  </SelectContent>
                </Select>
              </div>
            </div>
          )}

          <div className="space-y-2">
            <Label>Clients</Label>
            <div className="grid grid-cols-2 gap-3">
              {clientOptions.map((client) => (
                <label
                  key={client.value}
                  className="flex items-center gap-2 text-sm"
                >
                  <Checkbox
                    checked={clients.includes(client.value)}
                    onCheckedChange={(checked) =>
                      toggleClient(client.value, Boolean(checked))
                    }
                  />
                  {client.label}
                </label>
              ))}
            </div>
          </div>

          <div className="space-y-2">
            <label className="flex items-center gap-2 text-sm">
              <Checkbox
                checked={syncBeforeRun}
                onCheckedChange={(checked) =>
                  setSyncBeforeRun(Boolean(checked))
                }
              />
              Sync before run
            </label>
            <label className="flex items-center gap-2 text-sm">
              <Checkbox
                checked={copyMode}
                onCheckedChange={(checked) => setCopyMode(Boolean(checked))}
              />
              Copy mode (fallback)
            </label>
          </div>

          <div className="flex items-center gap-2 pt-2">
            <Button onClick={handleSave} disabled={saving}>
              {saving ? (
                <>
                  <Loader2 className="h-4 w-4 mr-2 animate-spin" />
                  Saving
                </>
              ) : (
                'Save'
              )}
            </Button>
            <Button
              variant="outline"
              onClick={runStatus}
              disabled={loadingStatus}
            >
              {loadingStatus ? 'Checking...' : 'Refresh Status'}
            </Button>
            <Button
              variant="outline"
              onClick={runApply}
              disabled={loadingStatus}
            >
              Apply / Repair
            </Button>
            <Button
              variant="outline"
              onClick={runUndo}
              disabled={loadingStatus}
            >
              Undo last
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Status</CardTitle>
          <CardDescription>Current link status per client.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          {loadingStatus ? (
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <Loader2 className="h-4 w-4 animate-spin" />
              Loading status...
            </div>
          ) : statuses.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              No status loaded yet.
            </p>
          ) : (
            statuses.map((status) => (
              <div key={`${status.scope}-${status.name}`} className="space-y-2">
                <div className="text-sm font-medium">
                  {status.scope} / {status.name}
                </div>
                <div className="text-xs text-muted-foreground break-all">
                  Source: {status.source}
                </div>
                <div className="space-y-1">
                  {status.targets.map((target) => (
                    <div
                      key={target.path}
                      className="flex items-center gap-2 text-xs"
                    >
                      <Badge variant={statusBadgeVariant(target.status)}>
                        {target.status}
                      </Badge>
                      <span className="break-all">{target.path}</span>
                    </div>
                  ))}
                </div>
              </div>
            ))
          )}
        </CardContent>
      </Card>
    </div>
  );
}
