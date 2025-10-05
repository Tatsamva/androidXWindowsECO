<script lang="ts">
  import axios from 'axios';
  import { invoke } from '@tauri-apps/api/core';
 import { push } from 'svelte-spa-router';
  let fileInput: HTMLInputElement;
  let selectedFile: File | null = null;
  let fileName: string = '';
  let errorMessage = '';
  let showConfirmModal = false;
  let showSuccessModal = false;
  let isDragging = false;
  let uploadProgress = 0;

  function handleFileSelect(event: Event | DragEvent) {
    const files = (event as DragEvent).dataTransfer?.files || (event.target as HTMLInputElement).files;
    if (files && files.length > 0) {
      selectedFile = files[0];
      fileName = selectedFile.name;
      errorMessage = '';
      uploadProgress = 0;
      showConfirmModal = true;
    }
  }
async function handledashboard() {
		await invoke("logout");
		push('/dashboard');
	}
  async function confirmUpload() {
    if (!selectedFile) return;

    let IP: string;
    try {
      IP = await invoke<string>('device_ip');
    } catch (err) {
      errorMessage = 'Failed to get device IP.';
      return;
    }

    const formData = new FormData();
    formData.append('file1', selectedFile, selectedFile.name);
    formData.append('file1_name', selectedFile.name);

    try {
      await axios.post(`http://${IP}:8080/`, formData, {
        onUploadProgress: (progressEvent) => {
          if (progressEvent.total) {
            uploadProgress = Math.round((progressEvent.loaded * 100) / progressEvent.total);
          }
        }
      });
      showSuccessModal = true;
      setTimeout(() => (showSuccessModal = false), 2000);
    } catch (error) {
      errorMessage = 'Upload failed.';
      console.error("❌ Upload Error:", error);
    }

    showConfirmModal = false;
    selectedFile = null;
    fileName = '';
    uploadProgress = 0;
  }

  function cancelUpload() {
    selectedFile = null;
    fileName = '';
    errorMessage = '';
    uploadProgress = 0;
    showConfirmModal = false;
  }

  function onDrop(event: DragEvent) {
    event.preventDefault();
    isDragging = false;
    handleFileSelect(event);
  }

  function onDragOver(event: DragEvent) {
    event.preventDefault();
  }
</script>

<style>
  .upload-box {
    border: 2px dashed #000;
    padding: 2rem;
    text-align: center;
    border-radius: 10px;
    cursor: pointer;
    background-color: white;
    color: black;
  }

  .upload-box.dragging {
    background-color: #f2f2f2;
  }

  .modal {
    position: fixed;
    top: 0;
    left: 0;
    width: 100vw;
    height: 100vh;
    background: rgba(0,0,0,0.5);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .modal-content {
    background: white;
    padding: 2rem;
    border-radius: 8px;
    text-align: center;
    color: black;
    width: 300px;
  }

  .progress-bar-container {
    width: 100%;
    background: #eee;
    border-radius: 8px;
    overflow: hidden;
    margin-top: 1rem;
    height: 20px;
  }

  .progress-bar {
    height: 100%;
    background: #4caf50;
    width: 0;
    transition: width 0.2s;
    color: white;
    text-align: center;
    font-size: 12px;
  }

  button {
    padding: 0.5rem 1rem;
    margin: 0.5rem;
    border: none;
    border-radius: 4px;
    cursor: pointer;
  }

  .btn-upload {
    background: black;
    color: white;
  }

  .btn-cancel {
    background: #ccc;
  }

  .file-box {
    margin-top: 1rem;
    background: #eee;
    padding: 1rem;
    border-radius: 8px;
  }

  .error {
    color: red;
    margin-top: 0.5rem;
  }

  .success-modal {
    color: green;
    background: white;
    padding: 1rem 2rem;
    border-radius: 8px;
  }
</style>

<div
  class="upload-box {isDragging ? 'dragging' : ''}"
  on:click={() => fileInput.click()}
  on:drop={onDrop}
  on:dragover={onDragOver}
  on:dragenter={() => (isDragging = true)}
  on:dragleave={() => (isDragging = false)}
>
  <p><strong>Upload File</strong></p>
  <p>Click or Drag & Drop</p>
  <input
    type="file"
    bind:this={fileInput}
    on:change={handleFileSelect}
    accept="*/*"
    style="display: none"
  />

  {#if fileName}
    <div class="file-box">
      <p>{fileName}</p>
    </div>
  {/if}

  {#if errorMessage}
    <p class="error">{errorMessage}</p>
  {/if}
</div>
 <button class="btn-upload" on:click={handledashboard} > home </button>

{#if showConfirmModal}
  <div class="modal">
    <div class="modal-content">
      <p>Upload file <strong>{fileName}</strong>?</p>
      <button class="btn-upload" on:click={confirmUpload}>Yes</button>
      <button class="btn-cancel" on:click={cancelUpload}>Cancel</button>

      {#if uploadProgress > 0}
        <div class="progress-bar-container">
          <div class="progress-bar" style="width: {uploadProgress}%">
            {uploadProgress}%
          </div>
        </div>
      {/if}
    </div>
   
 
  </div>
{/if}

{#if showSuccessModal}
  <div class="modal">
    <div class="modal-content success-modal">
      ✅ File uploaded successfully!
    </div>
  </div>
{/if}
