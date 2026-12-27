<script lang="ts">
  import {
    CloudBackupState,
    setCloudBackupContext
  } from '#lib/features/cloud-backup/CloudBackupState.svelte.ts';
  import CloudBackupSection from '#lib/features/cloud-backup/components/CloudBackupSection.svelte';

  setCloudBackupContext(new CloudBackupState());
</script>

<CloudBackupSection />
