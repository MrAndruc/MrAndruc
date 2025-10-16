<template>
  <div id="app" class="container">
    <header>
      <h1>Mi Portafolio de Desarrollo Web</h1>
      <p>Creando soluciones web a medida con un diseño excepcional.</p>
    </header>

    <main>
      <section id="contact">
        <h2>Pide tu página web</h2>
        <ContactForm />
      </section>

      <section id="payment-gateway">
        <h2>Pasarela de Pago</h2>
        <p>Próximamente: una pasarela de pago segura para contratar mis servicios directamente.</p>
      </section>
    </main>

    <footer>
      <p>&copy; 2024 Mi Portafolio. Todos los derechos reservados.</p>
    </footer>
  </div>
</template>

<script>
import ContactForm from './components/ContactForm.vue'

export default {
  name: 'App',
  components: {
    ContactForm
  }
}
</script>

<style scoped>
#app {
  text-align: center;
}

header {
  margin-bottom: 4rem;
}

header h1 {
  color: var(--color-accent);
  font-size: 2.5rem;
}

main section {
  margin-bottom: 3rem;
  padding: 2rem;
  border: 1px solid #333;
  border-radius: 8px;
  background-color: #2a2a2a;
}

footer {
  margin-top: 4rem;
  padding-top: 2rem;
  border-top: 1px solid #333;
  color: #888;
}
</style>