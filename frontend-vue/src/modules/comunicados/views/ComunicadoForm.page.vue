<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { dataDeHoje } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { createComunicadosRepository } from '../repository/comunicados.repository'
import { TIPOS_IMAGEM } from '../use-cases/comunicados'
import { useComunicadoFormViewModel } from '../viewmodels/useComunicadoForm.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const router = useRouter()
const id = route.params.id ? String(route.params.id) : undefined
const voltar = id ? `/comunicados/${id}` : '/comunicados'
const { form, situacao, carregando, pronto, salvando, erro, erros, carregar, escolher, removerImagem, salvar } =
  useComunicadoFormViewModel({
    id,
    repo: createComunicadosRepository(api),
    tr: { t: (key, params) => t(key, params ?? {}), te },
    hoje: () => dataDeHoje(new Date()),
    aoSalvar: (salvo) => router.push(`/comunicados/${salvo}`),
  })
onMounted(carregar)

const formulario = ref<HTMLFormElement | null>(null)
const campoImagem = ref<HTMLInputElement | null>(null)
async function enviar(publicar: boolean) {
  await salvar(publicar)
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
function aoEscolher(evento: Event) {
  escolher((evento.target as HTMLInputElement).files?.[0] ?? null)
}
function remover() {
  removerImagem()
  if (campoImagem.value) campoImagem.value.value = ''
}
const erroDe = (campo: string) => (erros.value[campo] ? t(erros.value[campo]) : undefined)
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <PageHeader :title="t(id ? 'comunicados.form.tituloEditar' : 'comunicados.form.tituloNovo')">
      <RouterLink :to="voltar" :aria-label="t('comunicados.form.fechar')" class="flex size-11 items-center justify-center rounded-lg hover:bg-accent-soft">
        <AppIcon name="close" />
      </RouterLink>
    </PageHeader>
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

    <Card v-else-if="pronto">
      <form ref="formulario" novalidate class="flex flex-col gap-4" @submit.prevent="enviar(true)">
        <FormField v-slot="attrs" :label="t('comunicados.form.titulo')" :error="erroDe('titulo')" required>
          <input v-bind="attrs" v-model="form.titulo" type="text" maxlength="120" />
        </FormField>
        <FormField v-slot="attrs" :label="t('comunicados.form.conteudo')" :error="erroDe('conteudo')" required>
          <textarea v-bind="attrs" v-model="form.conteudo" rows="6" maxlength="5000" />
        </FormField>
        <FormField v-slot="attrs" :label="t('comunicados.form.publico')">
          <select v-bind="attrs" disabled>
            <option>{{ t('comunicados.form.todaIgreja') }}</option>
          </select>
        </FormField>
        <div class="grid gap-4 sm:grid-cols-2">
          <FormField v-slot="attrs" :label="t('comunicados.form.data')" :hint="t('comunicados.form.dataAjuda')" :error="erroDe('data_publicacao')">
            <input v-bind="attrs" v-model="form.data_publicacao" type="date" />
          </FormField>
          <FormField v-slot="attrs" :label="t('comunicados.form.validade')" :hint="t('comunicados.form.validadeAjuda')" :error="erroDe('validade')">
            <input v-bind="attrs" v-model="form.validade" type="date" />
          </FormField>
        </div>
        <FormField v-slot="attrs" :label="t('comunicados.form.imagem')" :hint="t('comunicados.form.imagemAjuda')" :error="erroDe('imagem')">
          <input v-bind="attrs" ref="campoImagem" type="file" :accept="TIPOS_IMAGEM.join(',')" @change="aoEscolher" />
        </FormField>
        <p v-if="form.imagem_key" class="flex flex-wrap items-center gap-3 text-sm text-muted">
          {{ t('comunicados.form.imagemAtual') }}
          <AppButton variant="ghost" @click="remover">{{ t('comunicados.form.removerImagem') }}</AppButton>
        </p>
        <div class="flex flex-wrap justify-end gap-3">
          <LinkBotao :to="voltar" variant="secondary">{{ t('comunicados.form.cancelar') }}</LinkBotao>
          <AppButton variant="secondary" :loading="salvando" @click="enviar(false)">
            {{ t(situacao === 'RASCUNHO' ? 'comunicados.form.rascunho' : 'comunicados.form.salvar') }}
          </AppButton>
          <AppButton v-if="situacao === 'RASCUNHO' || situacao === 'RETIRADO'" type="submit" :loading="salvando">
            {{ t('comunicados.form.publicar') }}
          </AppButton>
        </div>
      </form>
    </Card>
  </div>
</template>
