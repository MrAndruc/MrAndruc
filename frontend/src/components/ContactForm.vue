<template>
  <div>
    <form @submit.prevent="submitForm" class="contact-form">
      <div class="form-group">
        <label for="name">Nombre</label>
        <input type="text" id="name" v-model="form.name" required />
      </div>
      <div class="form-group">
        <label for="email">Correo Electrónico</label>
        <input type="email" id="email" v-model="form.email" required />
      </div>
      <div class="form-group">
        <label for="message">Mensaje</label>
        <textarea id="message" v-model="form.message" required></textarea>
      </div>
      <button type="submit" class="submit-btn" :disabled="submitting">
        {{ submitting ? 'Enviando...' : 'Enviar Solicitud' }}
      </button>
    </form>
    <p v-if="feedbackMessage" :class="feedbackClass">{{ feedbackMessage }}</p>
  </div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'ContactForm',
  data() {
    return {
      form: {
        name: '',
        email: '',
        message: ''
      },
      submitting: false,
      feedbackMessage: '',
      feedbackClass: ''
    }
  },
  methods: {
    async submitForm() {
      this.submitting = true;
      this.feedbackMessage = '';

      try {
        const response = await axios.post('/api/contact', this.form);
        this.feedbackMessage = response.data;
        this.feedbackClass = 'feedback-success';
        // Limpiar el formulario
        this.form.name = '';
        this.form.email = '';
        this.form.message = '';
      } catch (error) {
        this.feedbackMessage = 'Hubo un error al enviar el mensaje. Por favor, inténtalo de nuevo.';
        this.feedbackClass = 'feedback-error';
        console.error('Error submitting form:', error);
      } finally {
        this.submitting = false;
      }
    }
  }
}
</script>

<style scoped>
.contact-form {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
  max-width: 600px;
  margin: 0 auto;
}

.form-group {
  display: flex;
  flex-direction: column;
  text-align: left;
}

.form-group label {
  margin-bottom: 0.5rem;
  font-weight: 600;
  color: var(--color-accent);
}

.form-group input,
.form-group textarea {
  padding: 0.8rem;
  border: 1px solid #444;
  border-radius: 4px;
  background-color: #333;
  color: var(--color-text);
  font-size: 1rem;
}

.submit-btn {
  padding: 1rem;
  border: none;
  border-radius: 4px;
  background-color: var(--color-primary);
  color: white;
  font-size: 1.1rem;
  font-weight: bold;
  cursor: pointer;
  transition: background-color 0.3s;
}

.submit-btn:hover {
  background-color: #e0352d;
}

.submit-btn:disabled {
  background-color: #555;
  cursor: not-allowed;
}

.feedback-success {
  margin-top: 1rem;
  color: var(--color-accent);
  font-weight: bold;
}

.feedback-error {
  margin-top: 1rem;
  color: var(--color-primary);
  font-weight: bold;
}
</style>